//! Build and run caller suites only on explicit request, outside the checkout.
use super::{env, fs, review::Snapshot, BTreeMap, BTreeSet, Command, Path, PathBuf, Result};
use std::{
    thread,
    time::{Duration, Instant},
};

struct Temp(PathBuf);
impl Temp {
    fn new(label: &str) -> Result<Self> {
        let dir = env::temp_dir().join(format!("mosdd-{label}-{}", std::process::id()));
        fs::create_dir(&dir)?;
        Ok(Self(dir))
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// File-backed pipes bound waiting even when a child fills its output before reading stdin.
pub fn execute(cmd: &mut Command, request: Option<&[u8]>) -> Result<String> {
    let seconds = if request.is_some() { 180 } else { 120 };
    let Temp(ref dir) = Temp::new("cmd")?;
    let stdin = dir.join("in");
    let stdout = dir.join("out");
    let stderr = dir.join("err");
    fs::write(&stdin, request.unwrap_or_default())?;
    let mut child = cmd
        .stdin(fs::File::open(stdin)?)
        .stdout(fs::File::create(&stdout)?)
        .stderr(fs::File::create(&stderr)?)
        .spawn()?;
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            let out = String::from_utf8_lossy(&fs::read(stdout)?).into_owned();
            let err = String::from_utf8_lossy(&fs::read(stderr)?).into_owned();
            if !status.success() {
                return Err(
                    format!("{} failed\n{out}{err}", cmd.get_program().to_string_lossy()).into(),
                );
            }
            if request.is_some() {
                return Ok(out);
            }
            return Ok(out + &err);
        }
        if start.elapsed() > Duration::from_secs(seconds) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!(
                "{} timed out after {seconds}s",
                cmd.get_program().to_string_lossy()
            )
            .into());
        }
        thread::sleep(Duration::from_millis(10));
    }
}

pub fn tests(path: &Path, src: &str) -> BTreeSet<String> {
    let rust = path.extension().is_some_and(|e| e == "rs");
    let mut names = BTreeSet::new();
    let mut class = "";
    let mut test = false;
    for line in src.lines() {
        if rust {
            let s = line.trim();
            if s.starts_with("#[test]") {
                test = true;
            }
            if test {
                if let Some((_, rest)) = s.split_once("fn ") {
                    if let Some((name, _)) = rest.split_once('(') {
                        names.insert(name.trim().to_owned());
                    }
                    test = false;
                }
            }
        } else {
            if !line.starts_with(char::is_whitespace) && !line.is_empty() && !line.starts_with('#')
            {
                class = line
                    .strip_prefix("class ")
                    .and_then(|t| t.split(['(', ':']).next())
                    .unwrap_or("");
            }
            let s = line.trim();
            if let Some(name) = s
                .strip_prefix("async ")
                .unwrap_or(s)
                .strip_prefix("def ")
                .and_then(|v| v.split('(').next())
                .filter(|v| v.starts_with("test"))
            {
                names.insert(if class.is_empty() {
                    name.to_owned()
                } else {
                    format!("{class}.{name}")
                });
            }
        }
    }
    names
}

pub struct Suite {
    core: Option<PathBuf>,
    sources: Vec<PathBuf>,
}
type Suites = BTreeMap<PathBuf, Suite>;

fn relative(parent: &Path, name: &str) -> Result<PathBuf> {
    use std::path::Component;
    let mut p = parent.to_owned();
    for part in Path::new(name).components() {
        match part {
            Component::Normal(n) => p.push(n),
            Component::CurDir => (),
            Component::ParentDir if p.pop() => (),
            _ => return Err(format!("unsafe test path {name}").into()),
        }
    }
    Ok(p)
}

pub fn declared(files: &Snapshot) -> Result<Suites> {
    let mut suites = Suites::new();
    let rust = match files
        .get(Path::new("mosdd.target"))
        .map(|b| std::str::from_utf8(b).map(str::trim))
        .transpose()?
    {
        Some("rust") => true,
        None | Some("python") => false,
        _ => return Err("mosdd.target must contain rust or python".into()),
    };
    let suffix = if rust { ".rs" } else { ".py" };
    let mut specs = false;
    for (path, data) in files {
        if !path.to_string_lossy().ends_with(".spec.md") {
            continue;
        }
        specs = true;
        let parent = path.parent().ok_or("missing spec directory")?;
        let mut sources = vec![parent.to_owned()];
        let mut modules = Vec::new();
        for line in std::str::from_utf8(data)?.lines() {
            let Some((kind, file)) = line.trim().split_once(':') else {
                continue;
            };
            if !matches!(kind, "Source" | "Test") || !file.trim().ends_with(suffix) {
                continue;
            }
            let name = relative(parent, file.trim())?;
            if !files.contains_key(&name) {
                return Err(format!("missing baseline input {}", name.display()).into());
            }
            if kind == "Test" {
                modules.push(name);
            } else if let Some(p) = name.parent() {
                sources.push(p.to_owned());
            }
        }
        let core = path.with_extension("").with_extension("dfy");
        for name in modules {
            suites.entry(name).or_insert_with(|| Suite {
                core: Some(core.clone()),
                sources: sources.clone(),
            });
        }
    }
    if !specs && !rust {
        for path in files.keys().filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("test_"))
                && p.extension().is_some_and(|x| x == "py")
        }) {
            let cores: Vec<_> = files
                .keys()
                .filter(|p| {
                    p.parent() == path.parent() && p.extension().is_some_and(|e| e == "dfy")
                })
                .collect();
            suites.insert(
                path.clone(),
                Suite {
                    core: if cores.len() == 1 {
                        Some(cores[0].clone())
                    } else {
                        None
                    },
                    sources: vec![],
                },
            );
        }
    }
    Ok(suites)
}

fn tool(name: &str, dir: &Path) -> Command {
    let mut cmd = Command::new(name);
    cmd.current_dir(dir)
        .env_clear()
        .env("CARGO_NET_OFFLINE", "true");
    for key in [
        "PATH",
        "HOME",
        "DOTNET_ROOT",
        "RUSTUP_HOME",
        "CARGO_HOME",
        "TMPDIR",
        "SYSTEMROOT",
    ] {
        if let Some(v) = env::var_os(key) {
            cmd.env(key, v);
        }
    }
    cmd
}

fn run(dir: &Path, path: &Path, suite: &Suite, verified: bool) -> Result<()> {
    let work = dir.join("candidate");
    let here = work.join(path.parent().ok_or("test directory")?);
    let rust = path.extension().is_some_and(|e| e == "rs");
    let mut paths = vec![here.clone()];
    if let Some(core) = &suite.core {
        if work.join(core).exists() {
            let mut build = tool("dafny", if rust { &here } else { dir });
            build.arg("build");
            if rust {
                build.args(["-t:rs", "--enforce-determinism", "-o", "verified_core"]);
            } else {
                build.args(["-t:py", "-o", "archive"]);
                paths.push(dir.join("archive-py"));
            }
            if verified {
                let lock = fs::read_to_string("mosdd.lock")?;
                if !lock
                    .lines()
                    .filter_map(|line| line.split_once("  "))
                    .any(|(_, path)| Path::new(path) == core)
                {
                    return Err(format!(
                        "unverified caller core {}: declare Source: {} in its sibling spec",
                        core.display(),
                        core.file_name()
                            .ok_or("missing core name")?
                            .to_string_lossy()
                    )
                    .into());
                }
                build.arg("--no-verify");
            }
            execute(build.arg(work.join(core)), None)?;
        }
    }
    if rust {
        let name = path.file_stem().ok_or("invalid Rust test name")?;
        let log = execute(
            tool("cargo", &here)
                .args(["test", "--offline", "--quiet", "--test"])
                .arg(name),
            None,
        )?;
        if !log.lines().any(|l| {
            l.starts_with("test result: ok. ") && !l.starts_with("test result: ok. 0 passed")
        }) {
            return Err(format!("empty or ignored Cargo suite\n{log}").into());
        }
        print!("{log}");
    } else {
        paths.extend(suite.sources.iter().map(|s| work.join(s)));
        let log = execute(
            tool("python3", &here)
                .env("PYTHONPATH", env::join_paths(paths)?)
                .args(["-B", "-S", "-m", "unittest", "discover", "-p"])
                .arg(path.file_name().ok_or("invalid test")?),
            None,
        )?;
        let count = log
            .lines()
            .rev()
            .find_map(|l| {
                l.strip_prefix("Ran ")?
                    .split_whitespace()
                    .next()?
                    .parse::<usize>()
                    .ok()
            })
            .unwrap_or(0);
        if count == 0 || log.contains(&format!("skipped={count})")) {
            return Err(format!("empty or skipped suite\n{log}").into());
        }
        print!("{log}");
    }
    Ok(())
}

// @spec:replay
pub fn replay(
    old: &Snapshot,
    new: &Snapshot,
    suites: &Suites,
    current: bool,
    verified: bool,
) -> Result<()> {
    for (path, suite) in suites {
        if !current && tests(path, std::str::from_utf8(&old[path])?).is_empty() {
            continue;
        }
        if !current
            && suite
                .core
                .as_ref()
                .is_some_and(|c| old.contains_key(&c.with_extension("lean")))
        {
            println!(
                "Legacy Lean suite requires separate replay: {}",
                path.display()
            );
            continue;
        }
        if let Some(core) = &suite.core {
            if old.contains_key(core) && !new.contains_key(core) {
                return Err(format!("missing {}", core.display()).into());
            }
        }
        println!(
            "{} {}",
            if current { "Testing" } else { "Replaying" },
            path.display()
        );
        let temp = Temp::new("suite")?;
        let work = temp.0.join("candidate");
        for (file, data) in new.iter().chain([(path, &old[path])]) {
            let dest = work.join(file);
            fs::create_dir_all(dest.parent().ok_or("invalid suite directory")?)?;
            fs::write(dest, data)?;
        }
        run(&temp.0, path, suite, verified)?;
    }
    Ok(())
}

// @spec:caller
pub fn current(files: &Snapshot, verified: bool) -> Result<()> {
    let suites = declared(files)?;
    if suites.is_empty() {
        return Err("no caller tests. Declare a matching Test: path in NAME.spec.md".into());
    }
    replay(files, files, &suites, true, verified)
}
