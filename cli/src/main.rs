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

fn principles(dir: &Path, candidates: &mut BTreeSet<String>) -> Result<PathBuf> {
    for parent in dir.ancestors() {
        let file = parent.join("principles.md");
        candidates.insert(display(&file));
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

#[derive(Default)]
struct Graph {
    proofs: Vec<(PathBuf, Vec<String>)>,
    inputs: BTreeSet<PathBuf>,
    policies: BTreeSet<String>,
    visited: BTreeSet<PathBuf>,
    gaps: Vec<String>,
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
        let p = path
            .canonicalize()
            .map_err(|e| format!("{}: {e}", path.display()))?;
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
        let policy = principles(p.parent().unwrap(), &mut self.policies)?;
        let content =
            fs::read_to_string(&policy).map_err(|e| format!("{}: {e}", display(&policy)))?;
        if content.trim().is_empty() {
            return Err(format!("{} is empty", display(&policy)).into());
        }
        self.inputs.insert(policy);
        self.inputs.insert(p.clone());
        let text = fs::read_to_string(&p)?;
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
                    self.visit(&file)?;
                    continue;
                }
                "Source" => source = true,
                "Test" => test = true,
                _ => continue,
            }
            if kind == "Test" {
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
            self.inputs.insert(file.clone());
            self.proofs.push((file, ids));
        }
        self.visiting.remove(&p);
        self.visited.insert(p);
        Ok(())
    }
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

fn main() {
    if let Err(error) = run() {
        eprintln!("sdd: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    use tree::Mode::*;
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
