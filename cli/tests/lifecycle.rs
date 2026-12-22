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
    // @spec:init
    // @spec:help
    let help = run(true, &["help"]);
    for args in [vec![], vec!["--help"], vec!["-h"]] {
        assert_eq!(run(true, &args), help);
    }
    assert!(help.contains("sdd check"));
    run(false, &["unknown"]);
    run(true, &["init", "a.spec.md"]);
    // @spec:principles @spec:bootstrap
    let initial = fs::read_to_string(dir.join("principles.md")).unwrap();
    assert!(!initial.trim().is_empty());
    put("principles.md", "Project rule");
    run(true, &["init"]);
    assert_eq!(
        fs::read_to_string(dir.join("principles.md")).unwrap(),
        "Project rule"
    );
    let a = "Source: a.rs\nTest: tests\n- [one] return 1\n";
    put("a.spec.md", a);
    run(false, &["init", "a.spec.md"]);
    assert_eq!(fs::read_to_string(dir.join("a.spec.md")).unwrap(), a);
    put("a.rs", "one");
    // @spec:coverage
    run(false, &["coverage", "a.spec.md"]);
    put("tests", "// @spec:one-more");
    run(false, &["coverage", "a.spec.md"]);
    put("tests", "// @spec:one");
    for bad in ["- missing", "- [one] duplicate", "- [two] "] {
        put("a.spec.md", &format!("{a}{bad}"));
        run(false, &["coverage", "a.spec.md"]);
    }
    put("a.spec.md", a);
    run(true, &["coverage", "a.spec.md"]);
    // @spec:local @spec:verify
    // @spec:tree @spec:check
    run(false, &["check"]);
    run(true, &["lock", "--", "true"]);
    let saved = fs::read_to_string(dir.join("sdd.lock")).unwrap();
    assert!(!saved.contains(dir.to_str().unwrap()));
    run(true, &["check"]);
    run(false, &["check", "--", "false"]);
    put("new file.rs", "unclaimed");
    run(false, &["check"]);
    fs::remove_file(dir.join("new file.rs")).unwrap();
    put("a.rs", "changed");
    run(false, &["check"]);
    run(false, &["lock", "--", "false"]);
    run(false, &["lock", "--", "cp", "tests", "a.rs"]);
    assert_eq!(fs::read_to_string(dir.join("sdd.lock")).unwrap(), saved);
    put("a.rs", "one");
    run(true, &["check", "--", "true"]);
    let verify = |p: &str| {
        run(
            true,
            &[
                "verify",
                p,
                "--",
                "test",
                "$(touch injected)",
                "=",
                "$(touch injected)",
            ],
        )
    };
    verify("a.spec.md");
    // @spec:invariants @spec:proofs
    run(false, &["prove"]);
    let spec = "Depends: a.spec.md\n## Invariants\n- [same] Identity preserves its input.\n";
    put("law.spec.md", spec);
    let proof = "theorem same (n : Nat) : id n = n := rfl";
    run(false, &["coverage", "law.spec.md"]);
    put("law.lean", "theorem other : True := trivial");
    run(false, &["coverage", "law.spec.md"]);
    put("law.lean", proof);
    run(true, &["prove", "law.spec.md"]);
    fs::create_dir(dir.join("sub")).unwrap();
    put(
        "sub/also.spec.md",
        "Depends: ../law.spec.md\n## Invariants\n- [other] True holds.\n",
    );
    put("sub/also.lean", "theorem other : True := trivial");
    let all = run(true, &["prove"]);
    assert_eq!(all.matches("law.lean proved same").count(), 1);
    assert!(all.contains("sub/also.lean proved other"));
    put("sub/also.lean", "theorem other : False := by sorry");
    run(false, &["prove"]);
    run(true, &["prove", "law.spec.md"]);
    put("sub/also.lean", "theorem other : True := trivial");
    assert_eq!(run(true, &["build", "law.spec.md"]), "law.spec.md\n");
    verify("law.spec.md");
    assert_eq!(run(true, &["build", "law.spec.md"]), "");
    for broken in [
        "theorem same : False := by sorry",
        "axiom fake : False\ntheorem same : False := fake",
        "theorem same : False := by trivial",
        "/- theorem\ntheorem same : True := trivial\n-/\ndef same := true",
    ] {
        put("law.lean", broken);
        assert!(run(true, &["status", "law.spec.md"]).contains("changed law.lean"));
        run(false, &["verify", "law.spec.md", "--", "touch", "ran"]);
        assert!(!dir.join("ran").exists());
    }
    put("law.lean", proof);
    assert_eq!(run(true, &["build", "law.spec.md"]), "");
    put("law.spec.md", &spec.replace("same", "bad.id"));
    run(false, &["prove", "law.spec.md"]);
    assert!(!dir.join("injected").exists());
    // @spec:order
    let b = "Source: b.rs\nTest: tests\n- [one] pass through\n";
    put("b.rs", "b");
    put("b.spec.md", &format!("{b}Depends: a.spec.md"));
    put("c.spec.md", &format!("{b}Depends: b.spec.md"));
    let build = || run(true, &["build", "c.spec.md"]);
    assert!(run(true, &["status", "b.spec.md"]).contains("unverified b.spec.md"));
    assert_eq!(build(), "b.spec.md\nc.spec.md\n");
    verify("b.spec.md");
    verify("c.spec.md");
    assert_eq!(build(), "");
    // @spec:drift
    fs::create_dir(dir.join("nested")).unwrap();
    put(
        "nested/sub.spec.md",
        "Source: ../a.rs\nTest: ../tests\n- [one] return 1\n",
    );
    verify("nested/sub.spec.md");
    put("principles.md", "New rule");
    assert_eq!(build(), "a.spec.md\nb.spec.md\nc.spec.md\n");
    assert!(run(true, &["status", "nested/sub.spec.md"]).contains("changed principles.md"));
    fs::create_dir(dir.join("nested/.git")).unwrap();
    run(false, &["coverage", "nested/sub.spec.md"]);
    run(true, &["init", "nested/other.spec.md"]);
    assert!(dir.join("nested/principles.md").is_file());
    verify("nested/sub.spec.md");
    put("principles.md", " ");
    run(false, &["verify", "a.spec.md", "--", "true"]);
    fs::remove_file(dir.join("principles.md")).unwrap();
    run(false, &["verify", "a.spec.md", "--", "true"]);
    put("principles.md", "Project rule");
    run(
        false,
        &["verify", "a.spec.md", "--", "cp", "a.rs", "principles.md"],
    );
    put("principles.md", "Project rule");
    assert_eq!(build(), "");
    put("a.rs", "two");
    assert_eq!(build(), "a.spec.md\nb.spec.md\nc.spec.md\n");
    assert!(run(true, &["status", "a.spec.md"]).contains("a.rs"));
    run(false, &["verify", "a.spec.md", "--", "false"]);
    run(false, &["verify", "a.spec.md", "--", "cp", "b.rs", "a.rs"]);
    assert_eq!(build(), "a.spec.md\nb.spec.md\nc.spec.md\n");
    put("a.rs", "one");
    assert_eq!(build(), "");
    fs::remove_file(dir.join("a.rs")).unwrap();
    assert_eq!(build(), "a.spec.md\nb.spec.md\nc.spec.md\n");
    assert!(run(true, &["status", "a.spec.md"]).contains("missing"));
    run(false, &["verify", "a.spec.md", "--", "true"]);
    put("a.rs", "two");
    verify("a.spec.md");
    assert_eq!(build(), "b.spec.md\nc.spec.md\n");
    for dep in ["missing", "c"] {
        put("a.spec.md", &format!("{a}Depends: {dep}.spec.md"));
        assert_eq!(run(false, &["build", "c.spec.md"]), "");
    }
    fs::remove_dir_all(dir).unwrap();
}

// @spec:usage
#[test]
fn verify_usage() {
    let expected = include_str!("../sdd.spec.md")
        .split_once("```text\n")
        .unwrap()
        .1
        .split_once("```")
        .unwrap()
        .0;
    for args in [
        vec!["verify"],
        vec!["verify", "a.spec.md"],
        vec!["verify", "a.spec.md", "--"],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_sdd"))
            .args(args)
            .output()
            .unwrap();
        let msg = String::from_utf8(out.stderr).unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        assert_eq!(msg, expected);
    }
}
