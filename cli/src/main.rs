#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

include!(concat!(env!("OUT_DIR"), "/verified.rs"));
use verified::_module::_default as Core;

mod cache;
mod caller;
mod init;
mod mutation;
mod review;
#[cfg(test)]
mod tests;
mod tree;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const HELP: &str = "sdd [--dev] [SUBTREE]  Check drift, rule links and Dafny proofs
                       --dev warns on drift and continues
sdd init [--target rust|python]  Choose a target in an empty directory
sdd test               Build and run current caller tests in temporary directories
sdd pre-commit         Verify staged files and run archived and current tests
sdd --setup            Print the SDD skill and Rust and Python examples
sdd lock               Verify and record the whole project in sdd.lock
sdd review [--staged] [--base REV] [--replay] [--require-review] [--prompt]
                       Compare with HEAD and optionally run archived tests";

fn display(path: &Path) -> String {
    path.strip_prefix(env::current_dir().unwrap_or_default())
        .unwrap_or(path)
        .display()
        .to_string()
}

// Inspect each component before following it, including a link followed by "..".
// @spec:paths
fn checked_path(path: &Path) -> Result<PathBuf> {
    let root = env::current_dir()?;
    let absolute = root.join(path);
    let parts = absolute
        .strip_prefix(&root)
        .map_err(|_| format!("outside project: {}", path.display()))?;
    let mut current = root.clone();
    let mut parts = parts.components().peekable();
    while let Some(part) = parts.next() {
        match part {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir if current != root => {
                current.pop();
            }
            std::path::Component::Normal(name) => {
                current.push(name);
                let meta = fs::symlink_metadata(&current)
                    .map_err(|e| format!("{}: {e}", current.display()))?;
                if meta.is_symlink() {
                    return Err(format!("symbolic link: {}", current.display()).into());
                }
                if parts.peek().is_some() && !meta.is_dir() {
                    return Err(format!("not a directory: {}", current.display()).into());
                }
            }
            _ => return Err(format!("outside project: {}", path.display()).into()),
        }
    }
    Ok(current)
}

fn input(path: &Path) -> Result<PathBuf> {
    let file = checked_path(path)?;
    if !file.is_file() {
        return Err(format!("expected regular file: {}", file.display()).into());
    }
    Ok(file)
}

// @spec:principles
fn principles(dir: &Path, candidates: &mut BTreeSet<String>) -> Result<PathBuf> {
    let root = env::current_dir()?;
    for parent in dir.ancestors() {
        let file = parent.join("principles.md");
        candidates.insert(display(&file));
        if file.is_symlink()
            || file.try_exists()?
            || parent == root
            || parent.join(".git").try_exists()?
        {
            return input(&file);
        }
    }
    Err("missing principles.md. Write project rules at the Git root. See sdd --setup".into())
}

struct Spec<'a> {
    rules: BTreeMap<&'a str, bool>,
    paths: Vec<(&'a str, &'a str)>,
}

// @spec:coverage
fn parse_spec<'a>(name: &str, text: &'a str) -> Result<Spec<'a>> {
    let mut rules = BTreeMap::new();
    let mut invariants = false;
    let mut paths = Vec::new();
    let mut source = false;
    let mut has_tests = false;
    for line in text.lines().map(str::trim_start) {
        match line.split_once(char::is_whitespace) {
            Some(("##", title)) => invariants = title.trim().eq_ignore_ascii_case("Invariants"),
            Some(("#", _)) => invariants = false,
            _ => {}
        }
        if let Some(rule) = line
            .strip_prefix('-')
            .filter(|rest| rest.starts_with(char::is_whitespace))
        {
            let rule = rule.trim_start();
            let (id, body) = rule
                .strip_prefix('[')
                .and_then(|s| s.split_once(']'))
                .ok_or_else(|| format!("{name}: expected - [id] rule"))?;
            if id.is_empty()
                || id.contains(char::is_whitespace)
                || body.trim().is_empty()
                || rules.insert(id, invariants).is_some()
            {
                return Err(format!("{name}: invalid or duplicate rule {line}").into());
            }
            continue;
        }
        let Some((kind, file)) = line.split_once(':') else {
            continue;
        };
        match kind {
            "Depends" | "Source" => source = true,
            "Test" => has_tests = true,
            _ => continue,
        }
        let file = file.trim();
        if file.is_empty() || file.contains('\0') {
            return Err(format!("{name}: invalid {kind} path").into());
        }
        if Path::new(file).is_absolute() {
            return Err(format!("{name}: {kind} path must be relative: {file}").into());
        }
        paths.push((kind, file));
    }
    if !source || rules.is_empty() || (!has_tests && rules.values().any(|inv| !inv)) {
        return Err(format!(
            "{name}: need Source: or Depends:, rules and Test: for ordinary rules. See sdd --setup."
        )
        .into());
    }
    Ok(Spec { rules, paths })
}

type Links = BTreeMap<String, BTreeSet<(PathBuf, usize)>>;

// Track quoted strings without importing an example or starting an interpreter.
fn python_comments(text: &str) -> BTreeSet<usize> {
    let mut rows = BTreeSet::new();
    let mut quote = None;
    for (n, line) in text.lines().enumerate() {
        if quote.is_none() && line.trim_start().starts_with('#') {
            rows.insert(n + 1);
        }
        let mut b = line.as_bytes();
        while let Some(&ch) = b.first() {
            if ch == b'\\' {
                b = b.get(2..).unwrap_or_default();
                continue;
            }
            if let Some((q, width)) = quote {
                if b.starts_with(&[q; 3][..width]) {
                    quote = None;
                    b = &b[width..];
                    continue;
                }
            } else if ch == b'#' {
                break;
            } else if matches!(ch, b'\'' | b'"') {
                let width = if b.starts_with(&[ch; 3]) { 3 } else { 1 };
                quote = Some((ch, width));
                b = &b[width..];
                continue;
            }
            b = &b[1..];
        }
    }
    rows
}

#[derive(Default, PartialEq)]
struct Graph {
    rust: bool,
    proofs: Vec<(PathBuf, Vec<String>)>,
    inputs: BTreeSet<PathBuf>,
    policies: BTreeSet<String>,
    visited: BTreeSet<PathBuf>,
    gaps: Vec<String>,
    owners: BTreeMap<(PathBuf, String), String>,
    visiting: BTreeSet<PathBuf>,
}

impl Graph {
    fn coverage(&self) -> Result<()> {
        if self.visited.is_empty() {
            return Err(
                "no specs found. Create NAME.spec.md with Source and Test paths. See sdd --setup"
                    .into(),
            );
        }
        let mut gaps = self.gaps.clone();
        if !gaps.is_empty() {
            gaps.sort();
            gaps.dedup();
            gaps.push("Put each @spec:id on a dedicated comment line beside the implementation in a declared Source. Repeat ordinary IDs separately in Test. Use # in Python or // in Dafny. See sdd --setup.".into());
            return Err(gaps.join("\n").into());
        }
        Ok(())
    }

    fn check_proofs(&self) -> Result<()> {
        let cache = if self
            .proofs
            .iter()
            .any(|(file, _)| file.extension().is_some_and(|v| v == "dfy"))
        {
            cache::Cache::new(self.rust).ok()
        } else {
            None
        };
        for (file, ids) in &self.proofs {
            let receipt = if file.extension().is_some_and(|v| v == "dfy") {
                cache.as_ref().and_then(|c| c.receipt(file, ids).ok())
            } else {
                None
            };
            if let Some(path) = &receipt {
                if !path.is_symlink() && fs::read(path).is_ok_and(|bytes| bytes == b"verified") {
                    println!("{} verified (cached)", display(file));
                    continue;
                }
            }
            prove(file, ids, self.rust)?;
            if let Some(path) = receipt {
                if let Ok(mut f) = fs::File::create_new(path) {
                    let _ = f.write_all(b"verified");
                }
            }
        }
        Ok(())
    }

    // @spec:mapping @spec:coverage
    fn markers(
        &mut self,
        file: &Path,
        name: &str,
        rules: &BTreeMap<&str, bool>,
        links: &mut Links,
        test: bool,
    ) -> Result<()> {
        let bytes = fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
        if test {
            std::str::from_utf8(&bytes)?;
        }
        let comments = file
            .extension()
            .is_some_and(|ext| ext == "py")
            .then(|| python_comments(&String::from_utf8_lossy(&bytes)));
        for (line, text) in String::from_utf8_lossy(&bytes).lines().enumerate() {
            if comments
                .as_ref()
                .is_some_and(|rows| !rows.contains(&(line + 1)))
            {
                continue;
            }
            let mut words = text.split_whitespace();
            if !matches!(words.next(), Some("//" | "#" | "--")) {
                continue;
            }
            for id in words.map_while(|s| s.strip_prefix("@spec:")) {
                if !rules.contains_key(id) {
                    continue;
                }
                let owner = self
                    .owners
                    .entry((file.to_owned(), id.to_owned()))
                    .or_insert_with(|| name.to_owned());
                if owner != name {
                    self.gaps.push(format!(
                        "{}: ambiguous @spec:{id} in {owner} and {name}",
                        display(file)
                    ));
                }
                links
                    .entry(id.to_owned())
                    .or_default()
                    .insert((file.to_owned(), line));
            }
        }
        Ok(())
    }

    // @spec:order
    fn visit(&mut self, path: &Path) -> Result<()> {
        let p = input(path)?;
        let name = display(&p);
        if !name.ends_with(".spec.md") {
            return Err(format!("expected .spec.md: {name}").into());
        }
        match Core::Visit(self.visited.contains(&p), self.visiting.contains(&p)) {
            0 => {
                self.visiting.insert(p.clone());
            }
            1 => return Ok(()),
            2 => return Err(format!("dependency cycle at {name}").into()),
            _ => return Err("invalid dependency decision".into()),
        }
        let parent = p.parent().ok_or("missing spec directory")?;
        let policy = principles(parent, &mut self.policies)?;
        let content =
            fs::read_to_string(&policy).map_err(|e| format!("{}: {e}", display(&policy)))?;
        if content.trim().is_empty() {
            return Err(format!("{} is empty", display(&policy)).into());
        }
        self.inputs.insert(policy);
        self.inputs.insert(p.clone());
        let text = fs::read_to_string(&p)?;
        let Spec { rules, paths } = parse_spec(&name, &text)?;
        let prefix = format!("Frozen: {name} ");
        let frozen: BTreeSet<_> = content
            .lines()
            .filter_map(|line| line.strip_prefix(&prefix))
            .flat_map(str::split_whitespace)
            .collect();
        let mut sources = Links::new();
        let mut tests = Links::new();
        for (kind, path) in paths {
            let file = parent.join(path);
            if kind == "Depends" {
                self.visit(&file)?;
                continue;
            }
            let file = input(&file)?;
            let links = if kind == "Test" {
                &mut tests
            } else {
                &mut sources
            };
            self.markers(&file, &name, &rules, links, kind == "Test")?;
            self.inputs.insert(file);
        }
        let mut ids = vec![];
        for (id, invariant) in rules {
            let source = sources.get(id);
            if Core::MissingSource(invariant, frozen.contains(id), source.is_some()) {
                self.gaps.push(format!("{name}: missing source @spec:{id}"));
            }
            if invariant {
                if !id.starts_with(|c: char| c.is_ascii_alphabetic())
                    || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                {
                    return Err(format!("{name}: invalid invariant identifier {id}").into());
                }
                ids.push(id.to_owned());
            }
            let shared =
                source.is_some_and(|lines| lines.len() == 1 && Some(lines) == tests.get(id));
            match Core::TestGap(invariant, tests.contains_key(id), shared) {
                0 => (),
                1 => self
                    .gaps
                    .push(format!("{name}: missing @spec:{id} in Test")),
                2 => self.gaps.push(format!(
                    "{name}: need distinct source and test lines for @spec:{id}"
                )),
                _ => return Err("invalid coverage decision".into()),
            }
        }
        // @spec:invariants
        if !ids.is_empty() {
            let stem = p.with_extension("");
            let dafny = stem.with_extension("dfy");
            let lean = stem.with_extension("lean");
            let file = if lean.is_symlink() || lean.try_exists()? {
                if dafny.is_symlink() || dafny.try_exists()? {
                    return Err(format!("{name}: ambiguous .dfy and .lean proofs").into());
                }
                input(&lean)?
            } else {
                input(&dafny)?
            };
            self.inputs.insert(file.clone());
            self.proofs.push((file, ids));
        }
        self.visiting.remove(&p);
        self.visited.insert(p);
        Ok(())
    }
}

fn files() -> Result<BTreeSet<String>> {
    let git = Command::new("git")
        .args(["ls-files", "-z", "-co", "--exclude-standard", "--", "."])
        .output()?;
    if !git.status.success() {
        return Err(format!(
            "{}Run from a Git project. For a new one, run git init and sdd --setup.",
            String::from_utf8_lossy(&git.stderr)
        )
        .into());
    }
    Ok(std::str::from_utf8(&git.stdout)?
        .split_terminator('\0')
        // Git's index retains deleted files until their removal is staged.
        .filter(|p| {
            !fs::symlink_metadata(p).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
        })
        .map(str::to_owned)
        .collect())
}

fn discover(paths: &BTreeSet<String>, scope: &Path) -> Result<Graph> {
    let mut graph = Graph::default();
    graph.policies.insert("sdd.target".to_owned());
    if paths.contains("sdd.target") {
        let target = input(Path::new("sdd.target"))?;
        graph.rust = match fs::read_to_string(&target)?.trim() {
            "rust" => true,
            "python" => false,
            _ => return Err("sdd.target must contain rust or python".into()),
        };
        graph.inputs.insert(target);
    } else if Path::new("sdd.target").try_exists()? {
        return Err("sdd.target must be tracked or nonignored".into());
    }
    for path in paths {
        if path.ends_with(".spec.md") && Path::new(path).starts_with(scope) {
            graph.visit(Path::new(path))?;
        }
    }
    // @spec:compile
    let root = env::current_dir()?;
    for path in paths
        .iter()
        .filter(|p| Path::new(p).extension().is_some_and(|ext| ext == "dfy"))
    {
        let file = root.join(path);
        if (Path::new(path).starts_with(scope) || graph.inputs.contains(&file))
            && !graph.proofs.iter().any(|(proof, _)| proof == &file)
        {
            graph.proofs.push((input(&file)?, Vec::new()));
        }
    }
    Ok(graph)
}

// @spec:proofs
fn prove(file: &Path, ids: &[String], rust: bool) -> Result<()> {
    let dir = env::temp_dir().join(format!("sdd-proof-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let result = if file.extension().is_some_and(|ext| ext == "dfy") {
        dafny(file, ids, &dir, rust)
    } else {
        audit(file, ids, &dir)
    };
    fs::remove_dir_all(&dir)?;
    result?;
    if ids.is_empty() {
        println!("{} compiled", display(file));
    } else {
        println!("{} proved {}", display(file), ids.join(", "));
    }
    Ok(())
}

fn dafny(file: &Path, ids: &[String], dir: &Path, rust: bool) -> Result<()> {
    let name = display(file);
    // shortcut: reserve include even in comments and strings until we track Dafny dependencies.
    let source = fs::read_to_string(file)?;
    if source
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|word| word == "include")
    {
        return Err(format!("{name}: include is unsupported in self-contained proofs").into());
    }
    for (command, option) in [
        ("audit", "--report-file=audit.txt"),
        ("build", "--log-format=csv;LogFileName=proof.csv"),
    ] {
        let mut cmd = Command::new("dafny");
        cmd.arg(command);
        if command == "build" {
            if rust {
                cmd.args(["-t:rs", "--enforce-determinism"])
                    .env("CARGO_NET_OFFLINE", "true");
            } else {
                cmd.arg("-t:py");
            }
            cmd.args(["-o", "candidate", "--print", "parsed.dfy"]);
        }
        let output = cmd
            .current_dir(dir)
            .arg(option)
            .arg(file)
            .output()
            .map_err(|e| format!("{name}: cannot run dafny {command}: {e}"))?;
        if !output.status.success() {
            return Err(format!(
                "{name}: Dafny {command} failed\n{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
            .into());
        }
        // Dafny 4.11 exits successfully even with audit findings.
        if command == "audit" {
            let findings = fs::read_to_string(dir.join("audit.txt"))?;
            if !findings.is_empty() {
                return Err(format!("{name}: Dafny audit findings\n{findings}").into());
            }
        }
    }
    if ids.is_empty() {
        return Ok(());
    }
    let results = fs::read_to_string(dir.join("proof.csv"))?;
    let parsed = fs::read_to_string(dir.join("parsed.dfy"))?;
    for id in ids {
        let prefix = format!("{id} (correctness),Passed,");
        if !results.lines().any(|line| line.starts_with(&prefix)) {
            return Err(format!("{name}: missing correctness result for {id}. Prove a top-level lemma {id}(...) with an explicit ensures clause. The name must match [{id}] exactly.").into());
        }
        check_lemma(&parsed, id).map_err(|reason| format!("{name}: {id} {reason}"))?;
    }
    mutation::check(&source, &parsed, ids, dir)
        .map_err(|e| format!("{name}:{e}\nRetry with sdd --dev. See sdd --setup.").into())
}

// Dafny 4.11's parsed print removes comments and indents nested declarations.
// Screen obvious placeholders. Reviewers still check the claim against intent.
fn check_lemma(parsed: &str, id: &str) -> Result<()> {
    let mut lines = parsed.lines();
    let found = lines.any(|line| {
        let Some(mut header) = line.strip_prefix("lemma ") else {
            return false;
        };
        while let Some(attr) = header.strip_prefix("{:") {
            let Some((_, rest)) = attr.split_once('}') else {
                return false;
            };
            header = rest.trim_start();
        }
        header.split(['(', '<']).next() == Some(id)
    });
    if !found {
        return Err("must be a top-level lemma".into());
    }
    for clause in lines.take_while(|line| line.starts_with(' ')) {
        if let Some(expr) = clause.strip_prefix("  ensures ") {
            let expr = expr.trim();
            let reflexive = [" == ", " <= ", " >= ", " <==> "]
                .iter()
                .any(|op| expr.split_once(op).is_some_and(|(a, b)| a == b));
            if !reflexive && expr != "true" && expr.chars().any(char::is_alphabetic) {
                return Ok(());
            }
        }
    }
    Err("needs a nontrivial postcondition".into())
}

fn audit(file: &Path, ids: &[String], dir: &Path) -> Result<()> {
    let compile = Command::new("lean")
        .env_remove("LEAN_PATH")
        .args(["-DwarningAsError=true", "-o"])
        .arg(dir.join("SddCandidate.olean"))
        .arg(file)
        .output()?;
    if !compile.status.success() {
        return Err(format!(
            "{}: Lean failed\n{}{}",
            display(file),
            String::from_utf8_lossy(&compile.stdout),
            String::from_utf8_lossy(&compile.stderr)
        )
        .into());
    }
    // IDs are validated ASCII identifiers.
    let code = include_str!("audit.lean").replace("__IDS__", &format!("{ids:?}"));
    let mut lean = Command::new("lean")
        .env("LEAN_PATH", dir)
        .args(["-DwarningAsError=true", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    lean.stdin
        .take()
        .ok_or("missing Lean stdin")?
        .write_all(code.as_bytes())?;
    let output = lean.wait_with_output()?;
    if !output.status.success() {
        return Err(format!(
            "{}: Lean audit failed\n{}",
            display(file),
            String::from_utf8_lossy(&output.stdout)
        )
        .into());
    }
    Ok(())
}

fn review(args: &[&str]) -> Result<()> {
    review::run(args).map_err(|e| format!("maintenance review failed\n{e}").into())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("sdd: {error}");
        std::process::exit(1);
    }
}

// @spec:local @spec:help @spec:usage @spec:setup
fn run() -> Result<()> {
    use tree::Mode::{Dev, Lock, Strict};
    let args: Vec<_> = env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["help" | "--help" | "-h"] => println!("{HELP}"),
        ["--setup"] => print!(
            "{}\n{}",
            include_str!("../../SKILL.md"),
            include_str!("setup.md")
        ),
        ["init", tail @ ..] => {
            let Some(target) = init::choice(tail) else {
                eprintln!("Choose sdd init --target rust or sdd init --target python");
                std::process::exit(2);
            };
            init::project(&target)?;
            caller::current(&review::working()?, false)?;
            tree::check(Lock, ".")?;
            println!("Created a verified example and installed pre-commit. Adapt the spec first. Run sdd test and sdd lock before staging changes.");
        }
        ["pre-commit"] => review::commit()?,
        ["test"] => caller::current(&review::working()?, false)?,
        [] => tree::check(Strict, ".")?,
        ["review", tail @ ..] => review(tail)?,
        ["lock"] => tree::check(Lock, ".")?,
        ["--dev"] => tree::check(Dev, ".")?,
        ["--dev", dir] if !dir.starts_with('-') && *dir != "lock" => tree::check(Dev, dir)?,
        [dir] if !dir.starts_with('-') => tree::check(Strict, dir)?,
        _ => {
            eprintln!("{HELP}");
            std::process::exit(2)
        }
    }
    Ok(())
}
