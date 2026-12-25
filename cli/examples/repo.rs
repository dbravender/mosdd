//! Checks for the MOSDD repository, never installed in downstream projects.
use std::{env, fs, path::Path, process::Command};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn run(cmd: &mut Command) -> Result<()> {
    if !cmd.status()?.success() {
        return Err(format!("command failed: {cmd:?}").into());
    }
    Ok(())
}
fn git(args: &[&str]) -> Result<String> {
    let result = Command::new("git").args(args).output()?;
    if !result.status.success() {
        return Err(String::from_utf8_lossy(&result.stderr).into_owned().into());
    }
    Ok(String::from_utf8(result.stdout)?)
}
fn clean_index(path: &str) -> Result<bool> {
    match Command::new("git")
        .args(["diff", "--cached", "--quiet", "--", path])
        .status()?
        .code()
    {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err("git diff failed".into()),
    }
}
fn cargo(args: &[&str]) -> Command {
    let mut c = Command::new("cargo");
    c.current_dir("cli").args(args);
    c
}

// @spec:tooling
fn check_lf() -> Result<()> {
    for line in git(&["ls-files", "--eol", "-co", "--exclude-standard"])?.lines() {
        if line
            .split_whitespace()
            .take(2)
            .any(|s| matches!(s, "i/crlf" | "i/mixed" | "w/crlf" | "w/mixed"))
        {
            return Err(format!("Expected LF: {line}").into());
        }
    }
    Ok(())
}

fn core() -> Result<()> {
    check_lf()?;
    run(Command::new("git").args(["diff", "--cached", "--check", "--", "."]))?;
    run(&mut cargo(&["fmt", "--all", "--check"]))?;
    run(&mut cargo(&[
        "clippy",
        "--frozen",
        "--all-targets",
        "--all-features",
        "--",
        "-D",
        "warnings",
    ]))?;
    mosdd(&[])?;
    let mut tests = cargo(&["test", "--frozen", "--all-targets", "--all-features"]);
    for name in git(&["rev-parse", "--local-env-vars"])?.lines() {
        tests.env_remove(name);
    }
    run(&mut tests)
}
fn mosdd(args: &[&str]) -> Result<()> {
    run(Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--frozen",
            "--manifest-path",
            "cli/Cargo.toml",
            "--",
        ])
        .args(args))
}

// @spec:workflow
fn pre_commit() -> Result<()> {
    if clean_index(".")? && !clean_index(":/")? {
        return Ok(());
    }
    let other = git(&["ls-files", "--others", "--exclude-standard", "--", "."])?;
    if !other.is_empty() {
        return Err(format!("Untracked MOSDD files: {other}").into());
    }
    mosdd(&["review", "--staged", "--replay"])?;
    core()
}

fn example(dir: &str, imports: &Path, suite: &str) -> Result<()> {
    run(Command::new("python3")
        .current_dir(dir)
        .env("PYTHONPATH", imports)
        .args(["-B", "-m", "unittest", suite]))
}

fn trials(tmp: &Path, all: bool) -> Result<()> {
    run(Command::new("dafny")
        .args(["test", "-t:py", "-o"])
        .arg(tmp.join("money"))
        .arg("trials/money/money.dfy"))?;
    example("trials/money", &tmp.join("money-py"), "test_money")?;
    if !all {
        return Ok(());
    }
    for test in ["commit", "mutations"] {
        run(&mut cargo(&[
            "test",
            "--frozen",
            "--test",
            test,
            "--",
            "--ignored",
        ]))?;
    }
    run(&mut cargo(&["test", "--frozen"]))?;
    run(Command::new("dafny")
        .args(["build", "-t:py", "-o"])
        .arg(tmp.join("hidden"))
        .arg("trials/hidden/hidden.dfy"))?;
    example("trials/hidden", &tmp.join("hidden-py"), "test_sampler")?;
    let mut models = Vec::new();
    for item in fs::read_dir("trials")? {
        let p = item?.path().join("property.dfy");
        if p.is_file() {
            models.push(p);
        }
    }
    models.sort();
    for name in ["attachment", "csv", "ranges"] {
        models.push(format!("trials/{name}/{name}.dfy").into());
    }
    for model in models {
        println!("{}", model.display());
        run(Command::new("dafny")
            .args(["test", "-t:py", "-o"])
            .arg(tmp.join("example"))
            .arg(model))?;
    }
    run(Command::new("shasum").current_dir("trials").args([
        "-a",
        "256",
        "-c",
        "pilot.sha256",
        "reference.sha256",
    ]))?;
    run(Command::new("go").current_dir("trials").args([
        "test",
        "-count=1",
        "./clean",
        "./glob",
        "./glob/pilot",
        "./unquote",
        "./csv",
        "./ranges",
        "./attachment",
        "./crdt",
        "./merge",
        "./recurrence",
    ]))?;
    for name in ["attachment", "csv", "ranges"] {
        fs::copy(
            format!("trials/{name}/replay/candidate.go"),
            tmp.join("candidate.go"),
        )?;
        fs::copy(
            format!("trials/{name}/{name}_test.go"),
            tmp.join("grid_test.go"),
        )?;
        run(Command::new("go")
            .args(["test", "-count=1"])
            .arg(tmp.join("candidate.go"))
            .arg(tmp.join("grid_test.go")))?;
    }
    for (dir, imports, suite) in [
        ("viterbi", "", "test_decoder"),
        ("inventory", "", "test_change"),
        ("checkout", "starter", "test_change"),
        ("checkout", "updated:starter", "tests.test_supermarket"),
        (
            ".",
            "checkout:checkout/starter",
            "compare_python.Translations",
        ),
    ] {
        example(&format!("trials/{dir}"), Path::new(imports), suite)?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let task = env::args().nth(1).ok_or("missing task")?;
    match task.as_str() {
        "check-lf" => check_lf(),
        "check" | "lock" => {
            check_lf()?;
            mosdd(if task == "lock" { &["lock"] } else { &[] })
        }
        "core" => core(),
        "pre-commit" => pre_commit(),
        "test" | "test-money" => {
            let tmp = env::temp_dir().join(format!("mosdd-examples-{}", std::process::id()));
            fs::create_dir(&tmp)?;
            let result = trials(&tmp, task == "test");
            fs::remove_dir_all(tmp)?;
            result
        }
        _ => Err("unknown repository task".into()),
    }
}
