//! Repository policy and the installed prek hook, exercised with a disposable Git index.
use std::{fs, path::Path, process::Command};

// @spec:tooling
#[test]
fn rust_only_tooling() {
    let listing = Command::new("git")
        .current_dir("..")
        .args(["ls-files", "-co", "--exclude-standard", "-z"])
        .output()
        .unwrap();
    assert!(listing.status.success());
    for name in std::str::from_utf8(&listing.stdout)
        .unwrap()
        .split_terminator('\0')
    {
        let path = Path::new(name);
        if !Path::new("..").join(path).exists() || path.starts_with("trials") {
            continue;
        }
        let allowed = matches!(
            name,
            ".gitattributes" | ".gitignore" | "cli/.gitignore" | ".github/workflows/verify.yml"
        ) || matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("rs" | "toml" | "lock" | "dfy" | "md")
        );
        assert!(allowed,"{name}: implement project tooling in Rust. Other languages belong to examples and proofs.");
    }
}

fn copy_project(dir: &Path) {
    fs::create_dir_all(dir.join("cli/examples")).unwrap();
    fs::copy("examples/repo.rs", dir.join("cli/examples/repo.rs")).unwrap();
    fs::create_dir_all(dir.join("cli/src")).unwrap();
    fs::create_dir_all(dir.join("cli/generated")).unwrap();
    for path in [
        "prek.toml",
        "SKILL.md",
        "cli/Cargo.toml",
        "cli/generated/sdd.rs",
        "cli/sdd.dfy",
        "cli/merge.dfy",
        "cli/lock.dfy",
        "cli/review.dfy",
        "cli/dependencies.dfy",
        "cli/Cargo.lock",
        "cli/.gitignore",
    ] {
        fs::copy(Path::new("..").join(path), dir.join(path)).unwrap();
    }
    for entry in fs::read_dir("src").unwrap() {
        let src = entry.unwrap();
        fs::copy(src.path(), dir.join("cli/src").join(src.file_name())).unwrap();
    }
}

const LOCK_ARGS: &[&str] = &[
    "run",
    "--frozen",
    "--manifest-path",
    "cli/Cargo.toml",
    "--example",
    "repo",
    "--",
    "lock",
];

// @spec:workflow
#[test]
#[ignore = "installs prek and exercises real commits in a disposable repository"]
fn installed_hook() {
    let tmp = std::env::temp_dir().join(format!("mosdd-commit-{}", std::process::id()));
    let dir = tmp.join("project");
    copy_project(&dir);
    let reviewer = tmp.join("reviewer");
    let invoke = |cmd: &str, args: &[&str], approved: bool, success: bool| {
        let mut c = Command::new(cmd);
        c.current_dir(&dir)
            .args(args)
            .env_remove("MOSDD_REVIEWER")
            .env_remove("CARGO_TARGET_DIR")
            .env("MOSDD_CHANGE_REASON", "Rename one to constant")
            .env("PREK_HOME", tmp.join("cache"))
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1");
        if approved {
            c.env("MOSDD_REVIEWER", &reviewer);
        }
        let output = c.output().unwrap();
        let msg = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.status.success(), success, "{cmd} {args:?}: {msg}");
        msg
    };
    let git = |args: &[&str]| invoke("git", args, false, true);
    git(&["init", "-q"]);
    git(&["config", "user.name", "Test"]);
    git(&["config", "user.email", "test@example.invalid"]);
    invoke("prek", &["install"], false, true);
    let put = |p: &str, v: &str| fs::write(dir.join(p), v).unwrap();
    put("principles.md", "Preserve behavior");
    put("mosdd.target", "rust\n");
    put("Cargo.toml","[package]\nname='sample'\nversion='0.1.0'\nedition='2021'\n[lib]\npath='a.rs'\n[[test]]\nname='test_a'\npath='test_a.rs'\n");
    let change = |id: &str, value: u8, approved: bool| {
        put(
            "a.spec.md",
            &format!("Source: a.rs\nTest: test_a.rs\n- [{id}] Return one.\n"),
        );
        put(
            "a.rs",
            &format!("// @spec:{id}\npub const VALUE:u8={value};"),
        );
        put(
            "test_a.rs",
            &format!(
                "// @spec:{id}\n#[test] fn test_value(){{assert_eq!(sample::VALUE,{value});}}"
            ),
        );
        invoke("cargo", LOCK_ARGS, approved, true);
        git(&["add", "."]);
    };
    change("one", 1, false);
    git(&["commit", "-qm", "baseline"]);
    let head = || git(&["rev-parse", "HEAD"]);
    let before = head();
    let blocked = || {
        let msg = invoke("git", &["commit", "-qm", "candidate"], false, false);
        assert_eq!(head(), before);
        msg
    };
    let generated = "cli/generated/sdd.rs";
    let stale = format!("{}\n", fs::read_to_string(dir.join(generated)).unwrap());
    put(generated, &stale);
    git(&["add", generated]);
    assert!(blocked().contains("differs from Dafny output"));
    assert_eq!(fs::read_to_string(dir.join(generated)).unwrap(), stale);
    git(&[
        "restore",
        "--source=HEAD",
        "--staged",
        "--worktree",
        generated,
    ]);
    change("one", 0, false);
    let failed = blocked();
    assert!(failed.contains("test_value"), "{failed}");
    compile_reviewer(&tmp, &reviewer);
    change("constant", 1, true);
    let failed = blocked();
    for signal in [
        "MOSDD EVALUATION REQUIRED",
        "removed rule [one]",
        "mosdd review --staged --prompt",
    ] {
        assert!(failed.contains(signal), "{failed}");
    }
    invoke("git", &["commit", "-qm", "reviewed"], true, true);
    assert_ne!(head(), before);
    fs::remove_dir_all(tmp).unwrap();
}

fn compile_reviewer(tmp: &Path, reviewer: &Path) {
    let source = tmp.join("reviewer.rs");
    fs::write(
        &source,
        r#"fn main() {
        assert!(std::io::read_to_string(std::io::stdin()).unwrap().contains("removed rule [one]"));
        println!("APPROVE\nReviewed the identifier rename.");
    }"#,
    )
    .unwrap();
    assert!(Command::new("rustc")
        .arg(source)
        .arg("-o")
        .arg(reviewer)
        .status()
        .unwrap()
        .success());
}
