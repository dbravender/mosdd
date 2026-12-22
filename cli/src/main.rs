#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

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
const HELP: &str = "sdd [--dev] [SUBTREE]  Check drift, rule links and Lean proofs
                       --dev warns on drift and continues
sdd lock               Verify and record the whole project in sdd.lock";

fn display(path: &Path) -> String {
    path.strip_prefix(env::current_dir().unwrap_or_default())
        .unwrap_or(path)
        .display()
        .to_string()
}

// Inspect each component before following it, including a link followed by "..".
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
    Err("missing principles.md".into())
}

struct Spec<'a> {
    rules: BTreeMap<&'a str, bool>,
    paths: Vec<(&'a str, &'a str)>,
}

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
            "{name}: need Source: or Depends:, rules and Test: for ordinary rules"
        )
        .into());
    }
    Ok(Spec { rules, paths })
}

#[derive(Default, PartialEq)]
struct Graph {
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
            return Err("no specs found".into());
        }
        let mut gaps = self.gaps.clone();
        if !gaps.is_empty() {
            gaps.sort();
            gaps.dedup();
            return Err(gaps.join("\n").into());
        }
        Ok(())
    }

    fn check_proofs(&self) -> Result<()> {
        for (file, ids) in &self.proofs {
            prove(file, ids)?;
        }
        Ok(())
    }

    fn visit(&mut self, path: &Path) -> Result<()> {
        let p = input(path)?;
        if self.visited.contains(&p) {
            return Ok(());
        }
        let name = display(&p);
        if !name.ends_with(".spec.md") {
            return Err(format!("expected .spec.md: {name}").into());
        }
        if !self.visiting.insert(p.clone()) {
            return Err(format!("dependency cycle at {name}").into());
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
        let mut links = BTreeSet::new();
        for (kind, path) in paths {
            let file = parent.join(path);
            if kind == "Depends" {
                self.visit(&file)?;
                continue;
            }
            let file = input(&file)?;
            if kind == "Test" {
                for (&id, &invariant) in &rules {
                    if invariant {
                        continue;
                    }
                    let owner = self
                        .owners
                        .entry((file.clone(), id.to_owned()))
                        .or_insert_with(|| name.clone());
                    if *owner != name {
                        self.gaps.push(format!(
                            "{}: ambiguous @spec:{id} in {owner} and {name}",
                            display(&file)
                        ));
                    }
                }
                let bytes = fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
                links.extend(
                    std::str::from_utf8(&bytes)?
                        .split_whitespace()
                        .filter_map(|s| s.strip_prefix("@spec:"))
                        .map(str::to_owned),
                );
            }
            self.inputs.insert(file);
        }
        let mut ids = vec![];
        for (id, invariant) in rules {
            if invariant {
                if !id.starts_with(|c: char| c.is_ascii_alphabetic())
                    || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                {
                    return Err(format!("{name}: invalid invariant identifier {id}").into());
                }
                ids.push(id.to_owned());
            } else if !links.contains(id) {
                self.gaps.push(format!("{name}: missing @spec:{id}"));
            }
        }
        if !ids.is_empty() {
            let file = input(&p.with_extension("").with_extension("lean"))?;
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
        return Err(String::from_utf8_lossy(&git.stderr).into_owned().into());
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
    for path in paths {
        if path.ends_with(".spec.md") && Path::new(path).starts_with(scope) {
            graph.visit(Path::new(path))?;
        }
    }
    Ok(graph)
}

fn prove(file: &Path, ids: &[String]) -> Result<()> {
    // Load the compiled declarations in a separate Lean process. Project output is diagnostic only.
    let dir = env::temp_dir().join(format!("sdd-lean-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let result = audit(file, ids, &dir);
    fs::remove_dir_all(&dir)?;
    result?;
    println!("{} proved {}", display(file), ids.join(", "));
    Ok(())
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

fn main() {
    if let Err(error) = run() {
        eprintln!("sdd: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    use tree::Mode::{Dev, Lock, Strict};
    let args: Vec<_> = env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["help" | "--help" | "-h"] => println!("{HELP}"),
        [] => tree::check(Strict, ".")?,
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
