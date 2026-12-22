mod tree;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const HELP: &str = "sdd init [NAME.spec.md]  Create principles.md and optionally a spec
sdd status [SPEC]       Show changes since verification
sdd build [SPEC]        Print affected specs in dependency order
sdd coverage SPEC       Check test and theorem links
sdd prove [SPEC]        Check Lean proofs for one tree or all discovered specs
sdd verify [SPEC]       Check coverage and Lean proofs, save local checkpoints
sdd lock                Check coverage and proofs, record the tree in sdd.lock
sdd check               Check sdd.lock, coverage and Lean proofs";

fn hash(value: impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    value.hash(&mut h);
    h.finish()
}

fn display(path: &Path) -> String {
    path.strip_prefix(env::current_dir().unwrap_or_default())
        .unwrap_or(path)
        .display()
        .to_string()
}

fn principles(dir: &Path) -> Result<PathBuf> {
    for parent in dir.ancestors() {
        let file = parent.join("principles.md");
        if file.try_exists()? || parent.join(".git").try_exists()? {
            return Ok(file);
        }
    }
    let cwd = env::current_dir()?;
    Ok(if dir.starts_with(&cwd) {
        cwd
    } else {
        dir.to_owned()
    }
    .join("principles.md"))
}

fn bootstrap(dir: &Path) -> Result<()> {
    let file = principles(dir)?;
    match fs::File::create_new(&file) {
        Ok(mut f) => writeln!(f, "# Project principles\n\n- Specify observable behavior before implementation.\n- State a prediction, test it against a baseline and keep counterexamples as regression tests.\n- Record project-wide constraints here.")?,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => (),
        Err(e) => return Err(e.into()),
    }
    println!("{}", display(&file));
    Ok(())
}

#[derive(Default, PartialEq)]
struct Module {
    inputs: BTreeMap<PathBuf, Option<u64>>,
}

impl Module {
    fn snapshot(&self) -> String {
        self.inputs
            .iter()
            .map(|(p, v)| format!("{v:?} {p:?}\n"))
            .collect()
    }
}

#[derive(Default)]
struct Graph {
    proofs: BTreeMap<PathBuf, Vec<String>>,
    gaps: Vec<String>,
    modules: BTreeMap<PathBuf, Module>,
    order: Vec<PathBuf>,
    visiting: BTreeSet<PathBuf>,
}

impl Graph {
    fn coverage(&self) -> Result<()> {
        if self.modules.is_empty() {
            return Err("no specs found".into());
        }
        let mut gaps = self.gaps.clone();
        for m in self.modules.values() {
            for (file, value) in &m.inputs {
                if value.is_none() {
                    gaps.push(format!("missing {}", display(file)));
                }
            }
        }
        if !gaps.is_empty() {
            gaps.sort();
            gaps.dedup();
            return Err(gaps.join("\n").into());
        }
        Ok(())
    }

    fn check_proofs(&self) -> Result<()> {
        if self.proofs.is_empty() {
            return Err("no invariants declared".into());
        }
        for (file, ids) in &self.proofs {
            prove(file, ids)?;
        }
        Ok(())
    }

    fn visit(&mut self, path: &Path) -> Result<PathBuf> {
        let p = path
            .canonicalize()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if self.modules.contains_key(&p) {
            return Ok(p);
        }
        let name = display(&p);
        if !name.ends_with(".spec.md") {
            return Err(format!("expected .spec.md: {name}").into());
        }
        if !self.visiting.insert(p.clone()) {
            return Err(format!("dependency cycle at {name}").into());
        }
        let mut m = Module::default();
        let policy = principles(p.parent().unwrap())?;
        let content = fs::read_to_string(&policy).map_err(|e| {
            format!(
                "{}: {e}. Run sdd init in the project root",
                display(&policy)
            )
        })?;
        if content.trim().is_empty() {
            return Err(format!("{} is empty", display(&policy)).into());
        }
        m.inputs.insert(policy, Some(hash(content.as_bytes())));
        let text = fs::read_to_string(&p)?;
        m.inputs.insert(p.clone(), Some(hash(text.as_bytes())));
        let mut rules = BTreeMap::new();
        let mut invariants = false;
        let mut links = BTreeSet::new();
        let mut source = false;
        let mut test = false;
        for line in text.lines() {
            if line.starts_with("## ") || line.starts_with("# ") {
                invariants = line.trim().eq_ignore_ascii_case("## Invariants");
            }
            if let Some(rule) = line.strip_prefix("- ") {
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
            let file = p.parent().unwrap().join(file.trim());
            match kind {
                "Depends" => {
                    source = true;
                    let dep = self.visit(&file)?;
                    let child = &self.modules[&dep];
                    m.inputs.extend(child.inputs.clone());
                    continue;
                }
                "Source" => source = true,
                "Test" => test = true,
                _ => continue,
            }
            let bytes = match fs::read(&file) {
                Ok(data) => data,
                Err(e) if e.kind() == ErrorKind::NotFound => {
                    m.inputs.insert(file, None);
                    continue;
                }
                Err(e) => return Err(format!("{}: {e}", file.display()).into()),
            };
            if kind == "Test" {
                links.extend(
                    std::str::from_utf8(&bytes)?
                        .split_whitespace()
                        .filter_map(|s| s.strip_prefix("@spec:"))
                        .map(str::to_owned),
                );
            }
            m.inputs.insert(file, Some(hash(&bytes)));
        }
        if !source || rules.is_empty() || (!test && rules.values().any(|inv| !inv)) {
            return Err(format!(
                "{name}: need Source: or Depends:, rules and Test: for ordinary rules"
            )
            .into());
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
                self.gaps.push(format!("{name}: missing @spec:{id}"))
            }
        }
        if !ids.is_empty() {
            let file = p.with_extension("").with_extension("lean");
            let fingerprint = match fs::read_to_string(&file) {
                Ok(code) => {
                    for id in &ids {
                        if !code
                            .lines()
                            .any(|line| line.split_whitespace().take(2).eq(["theorem", id]))
                        {
                            self.gaps
                                .push(format!("{}: missing theorem {id}", display(&file)));
                        }
                    }
                    Some(hash(code.as_bytes()))
                }
                Err(e) if e.kind() == ErrorKind::NotFound => None,
                Err(e) => return Err(e.into()),
            };
            m.inputs.insert(file.clone(), fingerprint);
            self.proofs.insert(file, ids);
        }
        self.visiting.remove(&p);
        self.order.push(p.clone());
        self.modules.insert(p.clone(), m);
        Ok(p)
    }
}

fn cache(path: &Path) -> Result<PathBuf> {
    Ok(env::home_dir()
        .ok_or("missing home directory")?
        .join(".cache/sdd")
        .join(format!("{:016x}", hash(path))))
}

fn files(pattern: &str) -> Result<BTreeSet<String>> {
    let git = Command::new("git")
        .args(["ls-files", "-z", "-co", "--exclude-standard", "--", pattern])
        .output()?;
    if !git.status.success() {
        return Err(String::from_utf8_lossy(&git.stderr).into_owned().into());
    }
    Ok(std::str::from_utf8(&git.stdout)?
        .split_terminator('\0')
        .map(str::to_owned)
        .collect())
}

fn discover(target: Option<&str>) -> Result<Graph> {
    let mut graph = Graph::default();
    if let Some(spec) = target {
        graph.visit(Path::new(spec))?;
    } else {
        for file in files("*.spec.md")? {
            graph.visit(Path::new(&file))?;
        }
    }
    Ok(graph)
}

fn plan(action: &str, target: Option<&str>) -> Result<()> {
    let graph = discover(target)?;
    if action == "prove" {
        return graph.check_proofs();
    }
    for path in graph.order {
        let m = &graph.modules[&path];
        let old = match fs::read_to_string(cache(&path)?) {
            Ok(s) => s,
            Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e.into()),
        };
        let current = m.snapshot();
        let name = display(&path);
        if action == "build" {
            if old != current {
                println!("{name}")
            }
            continue;
        }
        let state = if old.is_empty() {
            "unverified"
        } else if old == current {
            "clean"
        } else {
            "changed"
        };
        println!("{state} {name}");
        let previous = old.lines().collect::<BTreeSet<_>>();
        for ((file, v), line) in m.inputs.iter().zip(current.lines()) {
            if v.is_none() {
                println!("  missing {}", display(file))
            } else if !old.is_empty() && !previous.contains(line) {
                println!("  changed {}", display(file))
            }
        }
    }
    Ok(())
}

fn prove(file: &Path, ids: &[String]) -> Result<()> {
    let mut code = fs::read_to_string(file)?;
    for id in ids {
        code.push_str(&format!("\n#print {id}\n#print axioms {id}\n"));
    }
    let mut lean = Command::new("lean")
        .args(["-DwarningAsError=true", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run lean for {}: {e}", display(file)))?;
    lean.stdin.take().unwrap().write_all(code.as_bytes())?;
    let output = lean.wait_with_output()?;
    let report = String::from_utf8(output.stdout)?;
    if !output.status.success() {
        return Err(format!("{}: Lean failed\n{report}", display(file)).into());
    }
    for id in ids {
        let theorem = format!("theorem {id} ");
        let none = format!("'{id}' does not depend on any axioms");
        let prefix = format!("'{id}' depends on axioms: [");
        if !report.lines().any(|s| s.starts_with(&theorem))
            || !report.lines().any(|s| {
                s == none
                    || s.strip_prefix(&prefix)
                        .and_then(|s| s.strip_suffix(']'))
                        .is_some_and(|s| {
                            s.split(", ")
                                .all(|a| matches!(a, "propext" | "Classical.choice" | "Quot.sound"))
                        })
            })
        {
            return Err(format!(
                "{}: unverified theorem or unexpected axioms for {id}",
                display(file)
            )
            .into());
        }
    }
    println!("{} proved {}", display(file), ids.join(", "));
    Ok(())
}

fn verify(target: Option<&str>, coverage_only: bool) -> Result<()> {
    let graph = discover(target)?;
    graph.coverage()?;
    println!("All rules linked to tests or theorems");
    if coverage_only {
        return Ok(());
    }
    if !graph.proofs.is_empty() {
        graph.check_proofs()?;
    }
    if graph.modules != discover(target)?.modules {
        return Err("inputs changed during verification".into());
    }
    for path in &graph.order {
        if target.is_some() && graph.order.last() != Some(path) {
            continue;
        }
        let dest = cache(path)?;
        fs::create_dir_all(dest.parent().unwrap())?;
        let tmp = dest.with_extension(std::process::id().to_string());
        fs::File::create_new(&tmp)?.write_all(graph.modules[path].snapshot().as_bytes())?;
        fs::rename(tmp, dest)?;
        println!("verified {}", display(path));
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
    let args: Vec<_> = env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] | ["help" | "--help" | "-h"] => println!("{HELP}"),
        ["init"] => bootstrap(&env::current_dir()?)?,
        ["init", file] => {
            let title = Path::new(file)
                .file_name()
                .and_then(|s| s.to_str())
                .and_then(|s| s.strip_suffix(".spec.md"))
                .filter(|s| !s.trim().is_empty())
                .ok_or("expected NAME.spec.md")?;
            bootstrap(
                &env::current_dir()?
                    .join(file)
                    .parent()
                    .unwrap()
                    .canonicalize()?,
            )?;
            writeln!(fs::File::create_new(file)?,"# {title}\n\nSource: {title}.rs\nTest: {title}.test.rs\n\n- [example] Describe observable behavior.")?;
        }
        ["status" | "build" | "prove"] => plan(args[0], None)?,
        ["status" | "build" | "prove", file] => plan(args[0], Some(file))?,
        ["coverage", file] => verify(Some(file), true)?,
        ["verify"] => verify(None, false)?,
        ["verify", file] if *file != "--" => verify(Some(file), false)?,
        ["check" | "lock"] => tree::check(args[0] == "lock")?,
        ["verify" | "lock" | "check", ..] => {
            eprintln!(
                "Run project tests separately. Use sdd verify [SPEC], sdd lock or sdd check."
            );
            std::process::exit(2);
        }
        _ => {
            eprintln!("{HELP}");
            std::process::exit(2)
        }
    }
    Ok(())
}
