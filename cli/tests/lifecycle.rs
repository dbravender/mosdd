use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

const BASE: &str = "Source: a.rs\nTest: tests\n- [one] return 1\n";
const LAW: &str = "Depends: a.spec.md\n## Invariants\n- [same] Identity preserves its input.\n";
const PROOF: &str = "theorem same (n : Nat) : id n = n := rfl";

struct Repo {
    dir: PathBuf,
}

impl Repo {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("sdd-{name}-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        assert!(Command::new("git")
            .args(["init", "-q"])
            .current_dir(&dir)
            .status()
            .unwrap()
            .success());
        Self { dir }
    }
    fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .current_dir(&self.dir)
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "commit.gpgSign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?} {out:?}");
        String::from_utf8(out.stdout).unwrap()
    }
    fn command(&self) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_sdd"));
        cmd.current_dir(&self.dir).env_remove("SDD_TEST_EDIT");
        cmd
    }
    fn run(&self, args: &[&str]) -> String {
        let out = self.command().args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{args:?} {out:?}");
        assert!(out.stderr.is_empty(), "{args:?} {out:?}");
        String::from_utf8(out.stdout).unwrap()
    }
    fn fail(&self, args: &[&str], reason: &str) {
        let out = self.command().args(args).output().unwrap();
        failure(&out, reason);
    }
    fn put(&self, path: &str, content: &str) {
        fs::write(self.dir.join(path), content).unwrap();
    }
    fn base(&self) {
        self.put("principles.md", "Project rule");
        self.put("a.spec.md", BASE);
        self.put("a.rs", "one");
        self.put("tests", "// @spec:one");
        self.put("law.spec.md", LAW);
    }
    fn package(&self) {
        self.put("law.lean", PROOF);
        fs::create_dir_all(self.dir.join("pkg/sub")).unwrap();
        fs::create_dir(self.dir.join("pkg2")).unwrap();
        self.put(
            "pkg/sub/also.spec.md",
            "Depends: ../../law.spec.md\n## Invariants\n- [other] True holds.\n",
        );
        self.put("pkg/sub/also.lean", "theorem other : True := trivial");
        self.put("pkg/notes", "local");
        self.put("pkg2/notes", "sibling");
    }
}
impl Drop for Repo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn failure(out: &Output, reason: &str) {
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.starts_with("sdd: ") && err.contains(reason),
        "expected {reason:?}, got {out:?}"
    );
}

// @spec:help @spec:usage
#[test]
fn interface() {
    let repo = Repo::new("interface");
    let help = "sdd [--dev] [SUBTREE]  Check drift, rule links and Lean proofs
                       --dev warns on drift and continues
sdd lock               Verify and record the whole project in sdd.lock\n";
    for flag in ["help", "--help", "-h"] {
        assert_eq!(repo.run(&[flag]), help);
    }
    for args in [vec!["lock", "sub"], vec!["a", "b"], vec!["--unknown"]] {
        let out = repo.command().args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert_eq!(out.stdout, b"");
        assert_eq!(out.stderr, help.as_bytes());
    }
}

#[test]
fn coverage_and_drift() {
    let repo = Repo::new("coverage_and_drift");
    // @spec:local @spec:verify @spec:tree @spec:check
    repo.fail(&[], "missing sdd.lock");
    repo.fail(&["lock"], "no specs found");
    repo.put("Makefile", "test:\n\ttouch ran\n");
    repo.put("principles.md", "Project rule");
    let a = BASE;
    repo.put("a.spec.md", a);
    repo.put("a.rs", "one");
    // @spec:coverage
    repo.fail(&["lock"], "tests:");
    repo.put("tests", "// @spec:one-more");
    repo.fail(&["lock"], "a.spec.md: missing @spec:one");
    repo.put("tests", "// @spec:one");
    for (bad, reason) in [
        ("- missing", "expected - [id] rule"),
        ("- [one] duplicate", "invalid or duplicate rule"),
        ("- [two] ", "invalid or duplicate rule"),
        ("  - [two] uncovered", "missing @spec:two"),
        ("\t-\t[two] uncovered", "missing @spec:two"),
    ] {
        repo.put("a.spec.md", &format!("{a}{bad}"));
        repo.fail(&["lock"], reason);
    }
    repo.put("a.spec.md", &format!("{a}  - [two] indented"));
    repo.put("tests", "// @spec:one @spec:two");
    repo.run(&["lock"]);
    repo.put("tests", "// @spec:one");
    repo.put("a.spec.md", a);
    repo.run(&["lock"]);
    repo.run(&[]);
    let saved = fs::read_to_string(repo.dir.join("sdd.lock")).unwrap();
    assert!(!saved.contains(repo.dir.to_str().unwrap()));
    repo.put("new file.rs", "unclaimed");
    repo.fail(&[], "tree differs from sdd.lock: new file.rs");
    fs::remove_file(repo.dir.join("new file.rs")).unwrap();
    repo.put("tests", "// missing marker");
    repo.fail(&["lock"], "missing @spec:one");
    assert_eq!(
        fs::read_to_string(repo.dir.join("sdd.lock")).unwrap(),
        saved
    );
    repo.put("tests", "// @spec:one");
    repo.run(&[]);
    assert!(!repo.dir.join("ran").exists());
}

#[test]
fn proofs() {
    let repo = Repo::new("proofs");
    repo.base();
    // @spec:invariants @spec:proofs
    repo.fail(&["lock"], "law.lean:");
    repo.put("law.lean", "theorem other : True := trivial");
    repo.fail(&["lock"], "expected theorem same");
    for (broken, reason) in [
        (
            r#"axiom unsupported : False
theorem same : False := unsupported
#eval IO.println "'same' does not depend on any axioms""#,
            "uses unsupported axiom unsupported",
        ),
        ("#exit\ntheorem same : True := trivial", "Lean failed"),
        ("theorem same : False := by sorry", "Lean failed"),
        (
            "axiom fake : False\ntheorem same : False := fake",
            "uses unsupported axiom fake",
        ),
        ("theorem same : False := by trivial", "Lean failed"),
        (
            "/- theorem\ntheorem same : True := trivial\n-/\ndef same := true",
            "expected theorem same",
        ),
    ] {
        repo.put("law.lean", broken);
        repo.fail(&["lock"], reason);
    }
    repo.put(
        "law.lean",
        "theorem same {α : Type u} (a : α) : id a = a := rfl",
    );
    repo.run(&["lock"]);
    repo.put("law.lean", PROOF);
    repo.put("law.spec.md", &LAW.replace("same", "bad.id"));
    repo.fail(&["lock"], "invalid invariant identifier bad.id");
}

#[test]
fn lock_integrity() {
    let repo = Repo::new("lock_integrity");
    repo.base();
    // @spec:stableLock
    repo.put(
        "law.lean",
        &format!(
            r#"{PROOF}
#eval show IO Unit from do
  if (← IO.getEnv "SDD_TEST_EDIT").isSome then
    IO.FS.writeFile "sdd.lock" "intervening edit""#
        ),
    );
    repo.run(&["lock"]);
    let original = fs::read(repo.dir.join("sdd.lock")).unwrap();
    {
        let writer = fs::File::open(&repo.dir).unwrap();
        writer.try_lock().unwrap();
        repo.fail(&["lock"], "cannot lock project");
        assert_eq!(fs::read(repo.dir.join("sdd.lock")).unwrap(), original);
    }
    for args in [vec![], vec!["--dev"], vec!["lock"]] {
        let result = Command::new(env!("CARGO_BIN_EXE_sdd"))
            .current_dir(&repo.dir)
            .env("SDD_TEST_EDIT", "yes")
            .args(args)
            .output()
            .unwrap();
        failure(&result, "sdd.lock changed during verification");
        assert_eq!(
            fs::read_to_string(repo.dir.join("sdd.lock")).unwrap(),
            "intervening edit"
        );
        fs::write(repo.dir.join("sdd.lock"), &original).unwrap();
    }
}

#[test]
fn scope_and_dependencies() {
    let repo = Repo::new("scope_and_dependencies");
    repo.base();
    repo.package();
    // @spec:scope @spec:order
    let all = repo.run(&["lock"]);
    assert_eq!(all.matches("law.lean proved same").count(), 1);
    let report = repo.run(&["pkg"]);
    assert!(
        report.find("law.lean proved same").unwrap()
            < report.find("sub/also.lean proved other").unwrap()
    );
    repo.run(&["./pkg/sub/"]);
    for (bad, reason) in [
        ("pkg2", "no specs found"),
        ("..", "outside project"),
        ("missing", "missing:"),
        ("a.rs", "expected a directory"),
    ] {
        repo.fail(&[bad], reason);
    }
    repo.put("pkg2/notes", "changed");
    repo.put("pkg2/bad.spec.md", "broken");
    repo.fail(&[], "pkg2/bad.spec.md, pkg2/notes");
    repo.run(&["pkg"]);
    fs::remove_file(repo.dir.join("pkg2/bad.spec.md")).unwrap();
    repo.put("pkg2/notes", "sibling");
    repo.put("pkg/new", "unclaimed");
    repo.fail(&["pkg"], "tree differs from sdd.lock: pkg/new");
    fs::remove_file(repo.dir.join("pkg/new")).unwrap();
    fs::remove_file(repo.dir.join("pkg/notes")).unwrap();
    repo.fail(&["pkg"], "tree differs from sdd.lock: pkg/notes");
    repo.put("pkg/notes", "local");
    repo.put("a.rs", "changed");
    repo.fail(&["pkg"], "tree differs from sdd.lock: a.rs");
    repo.put("a.rs", "one");
    let a = BASE;
    for (dep, reason) in [("missing", "missing.spec.md:"), ("law", "dependency cycle")] {
        repo.put("a.spec.md", &format!("{a}Depends: {dep}.spec.md"));
        repo.fail(&["lock"], reason);
        repo.fail(&["pkg"], reason);
    }
    repo.put("a.spec.md", a);
}

// @spec:scope @spec:dev
#[test]
fn drift_survives_failed_discovery() {
    let repo = Repo::new("failed_discovery");
    repo.base();
    repo.package();
    repo.run(&["lock"]);
    repo.put("pkg/notes", "changed");
    repo.put("pkg/sub/also.spec.md", "unfinished");
    for args in [vec!["pkg"], vec!["--dev", "pkg"]] {
        let out = repo.command().args(&args).output().unwrap();
        failure(&out, "also.spec.md: need Source:");
        failure(
            &out,
            "tree differs from sdd.lock: pkg/notes, pkg/sub/also.spec.md",
        );
        if args.len() == 2 {
            failure(&out, "warning:");
        }
    }
}

#[test]
fn development_mode() {
    let repo = Repo::new("development_mode");
    repo.base();
    repo.package();
    repo.run(&["lock"]);
    // @spec:dev
    let previous = fs::read(repo.dir.join("sdd.lock")).unwrap();
    repo.put("sdd.lock", "# sdd tree v1\nbroken\n");
    repo.fail(&["--dev"], "invalid sdd.lock");
    fs::write(repo.dir.join("sdd.lock"), &previous).unwrap();
    repo.put("a.rs", "work in progress");
    for args in [vec!["--dev"], vec!["--dev", "pkg"]] {
        let out = repo.command().args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert_eq!(
            out.stderr,
            b"sdd: warning: tree differs from sdd.lock: a.rs\n"
        );
        assert_eq!(
            out.stdout,
            b"Test links checked\nlaw.lean proved same\npkg/sub/also.lean proved other\n"
        );
    }
    assert_eq!(fs::read(repo.dir.join("sdd.lock")).unwrap(), previous);
    repo.fail(&["pkg"], "tree differs from sdd.lock: a.rs");
    repo.put("tests", "missing");
    repo.fail(&["--dev", "pkg"], "a.spec.md: missing @spec:one");
    repo.put("tests", "// @spec:one");
    repo.put("law.lean", "theorem same : False := by sorry");
    repo.fail(&["--dev", "pkg"], "law.lean: Lean failed");
    repo.put("a.rs", "one");
    repo.put("law.lean", "theorem same : True := trivial");
    repo.fail(&["pkg"], "tree differs from sdd.lock: law.lean");
}

#[test]
fn principles_and_paths() {
    let repo = Repo::new("principles_and_paths");
    repo.base();
    repo.package();
    repo.run(&["lock"]);
    let a = BASE;
    // @spec:principles
    repo.put("principles.md", "New rule");
    repo.fail(&["pkg"], "tree differs from sdd.lock: principles.md");
    repo.put("principles.md", " ");
    repo.fail(&["lock"], "principles.md is empty");
    fs::remove_file(repo.dir.join("principles.md")).unwrap();
    repo.fail(&["lock"], "principles.md:");
    repo.put("principles.md", "Project rule");
    repo.run(&["pkg"]);
    repo.run(&[]);
    repo.put("pkg/principles.md", "Local rule");
    repo.run(&["lock"]);
    fs::remove_file(repo.dir.join("pkg/principles.md")).unwrap();
    repo.fail(
        &["pkg/sub"],
        "tree differs from sdd.lock: pkg/principles.md",
    );
    // @spec:paths
    repo.put("a.spec.md", &a.replace("a.rs", "a.rs/../a.rs"));
    repo.fail(&["lock"], "not a directory");
    repo.put("a.spec.md", a);
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        repo.put(".gitignore", "pkg/principles.md\nalias\n");
        repo.put("alt", "Another policy");
        repo.run(&["lock"]);
        symlink("../alt", repo.dir.join("pkg/principles.md")).unwrap();
        repo.fail(&[], "symbolic link");
        repo.fail(&["pkg"], "symbolic link");
        repo.fail(&["lock"], "symbolic link");
        fs::remove_file(repo.dir.join("pkg/principles.md")).unwrap();
        symlink("pkg", repo.dir.join("alias")).unwrap();
        repo.fail(&["alias"], "symbolic link");
        repo.put("a.spec.md", &format!("{a}Source: alias/notes"));
        repo.fail(&["lock"], "symbolic link");
        repo.put("a.spec.md", &format!("{a}Test: alias/../tests"));
        repo.fail(&["lock"], "symbolic link");
    }
}

// @spec:tree @spec:verify @spec:check
#[test]
fn committed_tree() {
    let repo = Repo::new("committed_tree");
    repo.put("principles.md", "Project rule");
    repo.put("a.spec.md", BASE);
    repo.put("a.rs", "one");
    repo.put("tests", "// @spec:one");
    repo.put("tracked.tmp", "included despite ignore rule");
    repo.git(&["add", "."]);
    repo.put(".gitignore", "*.tmp\n");
    repo.put("ignored.tmp", "not in snapshot");
    repo.git(&["add", ".gitignore"]);
    repo.git(&["commit", "-qm", "fixture"]);

    // Use the committed Git tree as an independent oracle for the entire lock.
    let tree = repo.git(&["ls-tree", "-r", "--format=%(objectname)  %(path)", "HEAD"]);
    let expected = format!("# sdd tree v1\n{tree}");
    assert_eq!(
        repo.run(&["lock"]),
        "Test links checked\nupdated sdd.lock\n"
    );
    let lock = repo.dir.join("sdd.lock");
    assert_eq!(fs::read_to_string(&lock).unwrap(), expected);
    repo.git(&["add", "sdd.lock"]);
    repo.git(&["commit", "-qm", "snapshot"]);
    repo.put("ignored.tmp", "ignored change");
    assert_eq!(repo.run(&[]), ". matches sdd.lock\nTest links checked\n");

    repo.put("a.rs", "two");
    repo.git(&["add", "a.rs"]);
    repo.put("a.rs", "three");
    repo.put("new file", "untracked");
    repo.put("tracked.tmp", "changed");
    let out = repo.command().output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stdout, b"");
    assert_eq!(
        out.stderr,
        b"sdd: tree differs from sdd.lock: a.rs, new file, tracked.tmp\n"
    );
    assert_eq!(fs::read_to_string(&lock).unwrap(), expected);
    repo.run(&["lock"]);
    let current = fs::read_to_string(&lock).unwrap();
    for file in ["a.rs", "new file", "tracked.tmp"] {
        let hash = repo.git(&["hash-object", file]);
        assert!(current
            .lines()
            .any(|row| row == format!("{}  {file}", hash.trim())));
    }
    repo.run(&[]);
}

// @spec:dev
#[test]
fn unstaged_deletion() {
    let repo = Repo::new("unstaged_deletion");
    repo.put("principles.md", "Rules");
    repo.put("a.spec.md", BASE);
    repo.put("a.rs", "one");
    repo.put("tests", "// @spec:one");
    repo.put("notes", "unreferenced");
    repo.git(&["add", "."]);
    repo.run(&["lock"]);
    fs::remove_file(repo.dir.join("notes")).unwrap();
    repo.fail(&[], "tree differs from sdd.lock: notes");
    let out = repo.command().arg("--dev").output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        out.stderr,
        b"sdd: warning: tree differs from sdd.lock: notes\n"
    );
    assert_eq!(out.stdout, b"Test links checked\n");
    fs::remove_file(repo.dir.join("a.rs")).unwrap();
    repo.fail(&["--dev"], "a.rs:");
}

// @spec:verify
#[test]
fn input_changes_during_proof() {
    let repo = Repo::new("input_changes_during_proof");
    repo.base();
    repo.put(
        "law.lean",
        &format!(
            r#"{PROOF}
#eval show IO Unit from do
  if (← IO.getEnv "SDD_TEST_EDIT").isSome then
    IO.FS.writeFile "a.rs" "changed during proof""#
        ),
    );
    repo.run(&["lock"]);
    let saved = fs::read(repo.dir.join("sdd.lock")).unwrap();
    for args in [vec![], vec!["--dev"], vec!["lock"]] {
        repo.put("a.rs", "one");
        let out = repo
            .command()
            .args(args)
            .env("SDD_TEST_EDIT", "yes")
            .output()
            .unwrap();
        failure(&out, "tree changed during verification");
        assert_eq!(
            fs::read_to_string(repo.dir.join("a.rs")).unwrap(),
            "changed during proof"
        );
        assert_eq!(fs::read(repo.dir.join("sdd.lock")).unwrap(), saved);
    }
}

// @spec:format
#[test]
fn invalid_lock_is_never_just_drift() {
    let repo = Repo::new("invalid_lock");
    repo.put("principles.md", "Rule");
    repo.put("a.spec.md", BASE);
    repo.put("a.rs", "one");
    repo.put("tests", "// @spec:one");
    let h = "a".repeat(40);
    for row in [
        format!("{h}  ../outside"),
        format!("{h}  /outside"),
        format!("{h}  sdd.lock"),
        format!("{}  a", h.to_uppercase()),
        format!("{h}  a\n{}  b", "b".repeat(64)),
        format!("{h}  a\n{h}  a"),
        format!("{h}  b\n{h}  a"),
    ] {
        repo.put("sdd.lock", &format!("# sdd tree v1\n{row}\n"));
        repo.fail(&["--dev"], "invalid sdd.lock");
    }
}

// @spec:proofs
#[test]
fn stale_lean_import() {
    let repo = Repo::new("stale_import");
    repo.base();
    repo.put(".gitignore", "*.olean\n");
    repo.put("Base.lean", "def claim : Prop := True");
    assert!(Command::new("lean")
        .current_dir(&repo.dir)
        .args(["-o", "Base.olean", "Base.lean"])
        .status()
        .unwrap()
        .success());
    repo.put("Base.lean", "def claim : Prop := False");
    repo.put("law.spec.md", &format!("Source: Base.lean\n{LAW}"));
    repo.put(
        "law.lean",
        "import Base\ntheorem same : claim := by unfold claim; trivial",
    );
    let out = repo
        .command()
        .env("LEAN_PATH", ".")
        .arg("lock")
        .output()
        .unwrap();
    failure(&out, "law.lean: Lean failed");
    assert!(!repo.dir.join("sdd.lock").exists());
}

// @spec:coverage
#[test]
fn shared_test_ids() {
    let repo = Repo::new("shared_ids");
    repo.put("principles.md", "Rule");
    repo.put("a.rs", "one");
    repo.put("a.spec.md", BASE);
    repo.put("tests", "// @spec:one @spec:two");
    repo.put(
        "b.spec.md",
        &BASE
            .replace("tests", "./tests")
            .replace("return 1", "return 2"),
    );
    repo.fail(&["lock"], "ambiguous @spec:one");
    repo.put("b.spec.md", &BASE.replace("[one]", "[two]"));
    repo.run(&["lock"]);
    repo.put("other", "// @spec:one");
    repo.put("b.spec.md", &BASE.replace("tests", "other"));
    repo.run(&["lock"]);
}

// @spec:order
#[test]
fn relative_declarations() {
    let repo = Repo::new("relative");
    repo.base();
    repo.put("law.lean", PROOF);
    for (kind, path) in [
        ("Source", "a.rs"),
        ("Test", "tests"),
        ("Depends", "a.spec.md"),
    ] {
        let file = repo.dir.join(path).canonicalize().unwrap();
        repo.put("law.spec.md", &format!("{kind}: {}\n{LAW}", file.display()));
        repo.fail(&["lock"], &format!("{kind} path must be relative"));
    }
}

// @spec:scope
#[test]
fn literal_git_paths() {
    let repo = Repo::new("literal_git");
    repo.base();
    repo.package();
    repo.run(&["lock"]);
    let out = repo
        .command()
        .env("GIT_LITERAL_PATHSPECS", "1")
        .arg("pkg")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(out.stdout, repo.run(&["pkg"]).as_bytes());
}
