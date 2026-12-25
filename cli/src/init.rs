use super::{env, fs, Command, Path, Result, Write};
use std::io::{self, IsTerminal};

const GUIDE: &str = include_str!("setup.md");

fn create(path: &str, data: &str) -> Result<()> {
    fs::File::create_new(path)?.write_all(data.as_bytes())?;
    Ok(())
}

fn git(args: &[&str]) -> Result<String> {
    let result = Command::new("git").args(args).output()?;
    if !result.status.success() {
        return Err(String::from_utf8(result.stderr)?.into());
    }
    Ok(String::from_utf8(result.stdout)?.trim().to_owned())
}

// @spec:target
pub fn choice(args: &[&str]) -> Option<String> {
    let name = match args {
        ["--target", target] => (*target).to_owned(),
        [] if io::stdin().is_terminal() => {
            eprint!("Choose a target (rust or python): ");
            let mut line = String::new();
            io::stdin().read_line(&mut line).ok()?;
            line.trim().to_owned()
        }
        _ => return None,
    };
    matches!(name.as_str(), "rust" | "python").then_some(name)
}

// @spec:init
pub fn project(target: &str) -> Result<()> {
    if fs::read_dir(".")?.any(|p| p.is_ok_and(|e| e.file_name() != ".git")) {
        return Err("mosdd init needs an empty directory. See mosdd --setup.".into());
    }
    let git_dir = Path::new(".git");
    if git_dir.is_symlink() {
        return Err("symbolic link .git".into());
    }
    if !git_dir.exists() {
        git(&["init", "-q"])?;
    }
    if Path::new(&git(&["rev-parse", "--show-toplevel"])?).canonicalize()? != env::current_dir()?
        || !git(&["ls-files"])?.is_empty()
        || !git(&["rev-list", "--all", "--max-count=1"])?.is_empty()
    {
        return Err("mosdd init requires a new Git root without history or staged files".into());
    }
    let hook = ".git/hooks/pre-commit";
    if Path::new(".git/hooks").is_symlink()
        || Path::new(hook).is_symlink()
        || Path::new(hook).try_exists()?
        || git(&["rev-parse", "--git-path", "hooks/pre-commit"])? != hook
    {
        return Err(
            "existing or redirected Git hook. Add mosdd pre-commit to your existing workflow."
                .into(),
        );
    }
    let rust = target == "rust";
    create("mosdd.target", &format!("{target}\n"))?;
    let extra: &[&str] = if rust {
        &["Cargo.toml", "price.rs", "test_price.rs"]
    } else {
        &["price.py", "test_price.py"]
    };
    // @spec:checkpoints
    for name in ["principles.md", "price.spec.md", "price.dfy"]
        .iter()
        .chain(extra)
    {
        let body = GUIDE
            .split_once(&format!("`{name}`\n```"))
            .and_then(|(_, s)| s.split_once('\n'))
            .and_then(|(_, s)| s.split_once("```"))
            .ok_or("missing starter template")?
            .0;
        if rust && *name == "price.spec.md" {
            create(
                name,
                &format!("Source: Cargo.toml\n{body}")
                    .replace(".py", ".rs")
                    .replace(
                    "Reject negative counts with ValueError and non-integers with TypeError.",
                    "Accept i64 counts. Return None for negative counts and Some(price) otherwise.",
                ),
            )?;
        } else {
            create(name, body)?;
        }
    }
    if rust {
        create(".gitignore", "/target/\n/verified_core-rust/\n")?;
    }
    fs::create_dir_all(".git/hooks")?;
    create(hook, "#!/bin/sh\nexec mosdd pre-commit\n")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(hook, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}
