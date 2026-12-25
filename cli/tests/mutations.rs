//! Rebuild one defect at a time outside the checkout. A build failure never counts as detection.
use std::{fs, path::Path, process::Command};

fn run(dir: &Path, test: &str, mutant: bool) {
    let mut cargo = Command::new(env!("CARGO"));
    cargo
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .args(["test", "--frozen", "--test", "lifecycle"]);
    if mutant {
        cargo.args(["--", "--exact", test]);
    }
    let out = cargo.output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let verdict = format!("test {test} ... FAILED");
    if mutant {
        assert!(
            out.status.code() == Some(101) && stdout.lines().any(|s| s == verdict),
            "expected {test} to detect the change: {out:?}"
        );
    } else {
        assert!(out.status.success(), "baseline failed: {out:?}");
    }
}

#[test]
#[ignore = "rebuilds the CLI repeatedly in a temporary directory"]
fn detect_known_defects() {
    let root = std::env::temp_dir().join(format!("mosdd-mutations-{}", std::process::id()));
    let dir = root.join("cli");
    fs::create_dir_all(&dir).unwrap();
    fs::copy("../SKILL.md", root.join("SKILL.md")).unwrap();
    for sub in ["src", "tests"] {
        fs::create_dir(dir.join(sub)).unwrap();
    }
    for path in [
        "Cargo.toml",
        "build.rs",
        "sdd.dfy",
        "merge.dfy",
        "lock.dfy",
        "review.dfy",
        "dependencies.dfy",
        "Cargo.lock",
        "src/main.rs",
        "src/setup.md",
        "src/review.rs",
        "src/cache.rs",
        "src/init.rs",
        "src/caller.rs",
        "src/mutation.rs",
        "src/tree.rs",
        "src/tests.rs",
        "tests/lifecycle.rs",
    ] {
        fs::copy(path, dir.join(path)).unwrap();
    }
    run(&dir, "", false);
    // @spec:binding
    let generated = fs::read_dir(dir.join("target/debug/build"))
        .unwrap()
        .flatten()
        .map(|e| e.path().join("out/sdd-rust/src/sdd.rs"))
        .find(|p| p.is_file())
        .unwrap();
    let original = fs::read_to_string(&generated).unwrap();
    let mut mutant = original.clone();
    let start = mutant.find("pub fn Clean(").unwrap();
    let body = start + mutant[start..].find('{').unwrap() + 1;
    let end = body + mutant[body..].find('}').unwrap();
    mutant.replace_range(body..end, " true ");
    fs::write(&generated, mutant).unwrap();
    run(&dir, "committed_tree", true);
    fs::write(&generated, original).unwrap();
    run(&dir, "", false);
    for (file, before, after, test) in [
        ("main", r#""-co""#, r#""-o""#, "committed_tree"),
        (
            "tree",
            "if before != snapshot(scope, &extra)? || graph != discover(&tracked, scope)? {",
            "if false {",
            "input_changes_during_proof",
        ),
        (
            "main",
            "std::process::exit(1);",
            "std::process::exit(3);",
            "coverage_and_drift",
        ),
        (
            "tree",
            r#"changes.join(", ")"#,
            "changes.len()",
            "committed_tree",
        ),
        (
            "tree",
            "graph.check_proofs()?;",
            "if false { graph.check_proofs()?; }",
            "proofs",
        ),
        (
            "tree",
            "graph.coverage()?;",
            "if false { graph.coverage()?; }",
            "coverage_and_drift",
        ),
        (
            "tree",
            "if mode == Mode::Strict {",
            "if mode == Mode::Strict && false {",
            "committed_tree",
        ),
    ] {
        let path = dir.join(format!("src/{file}.rs"));
        let original = fs::read_to_string(&path).unwrap();
        assert_eq!(
            original.matches(before).count(),
            1,
            "stale mutation: {before}"
        );
        fs::write(&path, original.replace(before, after)).unwrap();
        run(&dir, test, true);
        fs::write(&path, original).unwrap();
        println!("{test} caught {before} → {after}");
    }
    fs::remove_dir_all(root).unwrap();
}
