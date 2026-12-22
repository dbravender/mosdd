use std::{fs, process::Command};

#[test]
fn lifecycle() {
    let dir = std::env::temp_dir().join(format!("sdd-check-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    assert!(Command::new("git")
        .args(["init", "-q"])
        .current_dir(&dir)
        .status()
        .unwrap()
        .success());
    let run = |ok: bool, args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_sdd"))
            .current_dir(&dir)
            .env("HOME", &dir)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.success(), ok, "{args:?} {out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let put = |p: &str, s: &str| fs::write(dir.join(p), s).unwrap();
    // @spec:help
    let help = run(true, &["help"]);
    for flag in ["--help", "-h"] {
        assert_eq!(run(true, &[flag]), help);
    }
    assert!(help.contains("sdd [--dev] [SUBTREE]"));
    let lock = |ok| run(ok, &["lock"]);
    let check = |ok| run(ok, &[]);
    // @spec:local @spec:verify @spec:tree @spec:check
    check(false);
    lock(false);
    put("Makefile", "test:\n\ttouch ran\n");
    put("principles.md", "Project rule");
    let a = "Source: a.rs\nTest: tests\n- [one] return 1\n";
    put("a.spec.md", a);
    put("a.rs", "one");
    // @spec:coverage
    lock(false);
    put("tests", "// @spec:one-more");
    lock(false);
    put("tests", "// @spec:one");
    for bad in [
        "- missing",
        "- [one] duplicate",
        "- [two] ",
        "  - [two] uncovered",
    ] {
        put("a.spec.md", &format!("{a}{bad}"));
        lock(false);
    }
    put("a.spec.md", &format!("{a}  - [two] indented"));
    put("tests", "// @spec:one @spec:two");
    lock(true);
    put("tests", "// @spec:one");
    put("a.spec.md", a);
    lock(true);
    check(true);
    let saved = fs::read_to_string(dir.join("sdd.lock")).unwrap();
    assert!(!saved.contains(dir.to_str().unwrap()));
    put("new file.rs", "unclaimed");
    check(false);
    fs::remove_file(dir.join("new file.rs")).unwrap();
    put("tests", "// missing marker");
    lock(false);
    assert_eq!(fs::read_to_string(dir.join("sdd.lock")).unwrap(), saved);
    put("tests", "// @spec:one");
    check(true);
    // @spec:invariants @spec:proofs
    let spec = "Depends: a.spec.md\n## Invariants\n- [same] Identity preserves its input.\n";
    put("law.spec.md", spec);
    let proof = "theorem same (n : Nat) : id n = n := rfl";
    lock(false);
    put("law.lean", "theorem other : True := trivial");
    lock(false);
    for broken in [
        r#"axiom unsupported : False
theorem same : False := unsupported
#eval IO.println "'same' does not depend on any axioms""#,
        "#exit\ntheorem same : True := trivial",
        "theorem same : False := by sorry",
        "axiom fake : False\ntheorem same : False := fake",
        "theorem same : False := by trivial",
        "/- theorem\ntheorem same : True := trivial\n-/\ndef same := true",
    ] {
        put("law.lean", broken);
        lock(false);
    }
    put(
        "law.lean",
        "theorem same {α : Type u} (a : α) : id a = a := rfl",
    );
    lock(true);
    // @spec:stableLock
    put(
        "law.lean",
        &format!(
            r#"{proof}
#eval show IO Unit from do
  if (← IO.getEnv "SDD_TEST_EDIT").isSome then
    IO.FS.writeFile "sdd.lock" "intervening edit""#
        ),
    );
    lock(true);
    let original = fs::read(dir.join("sdd.lock")).unwrap();
    {
        let writer = fs::File::open(&dir).unwrap();
        writer.try_lock().unwrap();
        lock(false);
        assert_eq!(fs::read(dir.join("sdd.lock")).unwrap(), original);
    }
    for args in [vec![], vec!["--dev"], vec!["lock"]] {
        let result = Command::new(env!("CARGO_BIN_EXE_sdd"))
            .current_dir(&dir)
            .env("SDD_TEST_EDIT", "yes")
            .args(args)
            .output()
            .unwrap();
        assert!(!result.status.success());
        assert_eq!(
            fs::read_to_string(dir.join("sdd.lock")).unwrap(),
            "intervening edit"
        );
        fs::write(dir.join("sdd.lock"), &original).unwrap();
    }
    put("law.lean", proof);
    put("law.spec.md", &spec.replace("same", "bad.id"));
    lock(false);
    put("law.spec.md", spec);
    // @spec:scope @spec:order
    fs::create_dir_all(dir.join("pkg/sub")).unwrap();
    fs::create_dir(dir.join("pkg2")).unwrap();
    put(
        "pkg/sub/also.spec.md",
        "Depends: ../../law.spec.md\n## Invariants\n- [other] True holds.\n",
    );
    put("pkg/sub/also.lean", "theorem other : True := trivial");
    put("pkg/notes", "local");
    put("pkg2/notes", "sibling");
    let all = lock(true);
    assert_eq!(all.matches("law.lean proved same").count(), 1);
    let scoped = |ok| run(ok, &["pkg"]);
    let report = scoped(true);
    assert!(
        report.find("law.lean proved same").unwrap()
            < report.find("sub/also.lean proved other").unwrap()
    );
    run(true, &["./pkg/sub/"]);
    for bad in ["pkg2", "..", "missing", "a.rs"] {
        run(false, &[bad]);
    }
    put("pkg2/notes", "changed");
    put("pkg2/bad.spec.md", "broken");
    check(false);
    scoped(true);
    fs::remove_file(dir.join("pkg2/bad.spec.md")).unwrap();
    put("pkg2/notes", "sibling");
    put("pkg/new", "unclaimed");
    scoped(false);
    fs::remove_file(dir.join("pkg/new")).unwrap();
    fs::remove_file(dir.join("pkg/notes")).unwrap();
    scoped(false);
    put("pkg/notes", "local");
    put("a.rs", "changed");
    scoped(false);
    put("a.rs", "one");
    // @spec:dev
    let previous = fs::read(dir.join("sdd.lock")).unwrap();
    put("sdd.lock", "# sdd tree v1\nbroken\n");
    run(false, &["--dev"]);
    fs::write(dir.join("sdd.lock"), &previous).unwrap();
    let dev = |ok| {
        let out = Command::new(env!("CARGO_BIN_EXE_sdd"))
            .current_dir(&dir)
            .args(["--dev", "pkg"])
            .output()
            .unwrap();
        assert_eq!(out.status.success(), ok, "{out:?}");
        assert!(String::from_utf8(out.stderr)
            .unwrap()
            .contains("warning: tree differs from sdd.lock"));
        String::from_utf8(out.stdout).unwrap()
    };
    put("a.rs", "work in progress");
    run(true, &["--dev"]);
    let output = dev(true);
    assert!(output.contains("proved other"));
    assert!(!output.contains("matches sdd.lock"));
    assert_eq!(fs::read(dir.join("sdd.lock")).unwrap(), previous);
    scoped(false);
    put("tests", "missing");
    dev(false);
    put("tests", "// @spec:one");
    put("law.lean", "theorem same : False := by sorry");
    dev(false);
    put("a.rs", "one");
    put("law.lean", "theorem same : True := trivial");
    scoped(false);
    put("law.lean", proof);
    for dep in ["missing", "law"] {
        put("a.spec.md", &format!("{a}Depends: {dep}.spec.md"));
        lock(false);
        scoped(false);
    }
    put("a.spec.md", a);
    // @spec:principles
    put("principles.md", "New rule");
    scoped(false);
    put("principles.md", " ");
    lock(false);
    fs::remove_file(dir.join("principles.md")).unwrap();
    lock(false);
    put("principles.md", "Project rule");
    scoped(true);
    check(true);
    put("pkg/principles.md", "Local rule");
    lock(true);
    fs::remove_file(dir.join("pkg/principles.md")).unwrap();
    run(false, &["pkg/sub"]);
    // @spec:paths
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        put(".gitignore", "pkg/principles.md\nalias\n");
        put("alt", "Another policy");
        lock(true);
        symlink("../alt", dir.join("pkg/principles.md")).unwrap();
        check(false);
        scoped(false);
        lock(false);
        fs::remove_file(dir.join("pkg/principles.md")).unwrap();
        symlink("pkg", dir.join("alias")).unwrap();
        run(false, &["alias"]);
        put("a.spec.md", &format!("{a}Source: alias/notes"));
        lock(false);
        put("a.spec.md", &format!("{a}Test: alias/../tests"));
        lock(false);
    }
    assert!(!dir.join("ran").exists());
    fs::remove_dir_all(dir).unwrap();
}

// @spec:usage
#[test]
fn invalid_usage() {
    for args in [vec!["lock", "sub"], vec!["a", "b"], vec!["--unknown"]] {
        let out = Command::new(env!("CARGO_BIN_EXE_sdd"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(String::from_utf8(out.stderr)
            .unwrap()
            .contains("sdd [--dev] [SUBTREE]"));
    }
}
