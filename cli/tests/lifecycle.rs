use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

const SOURCE: &str = "one\n// @spec:one @spec:same @spec:other";
const BASE: &str = "Source: a.rs\nTest: tests\n- [one] return 1\n";
const LAW: &str =
    "Source: a.rs\nDepends: a.spec.md\n## Invariants\n- [same] Identity preserves its input.\n";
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
        cmd.current_dir(&self.dir)
            // Cargo injects this for tests. macOS strips it at /usr/bin/git.
            .env_remove("DYLD_FALLBACK_LIBRARY_PATH")
            .env_remove("SDD_REVIEWER")
            .env_remove("SDD_CHANGE_REASON")
            .env_remove("SDD_TEST_EDIT");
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
        self.put("a.rs", SOURCE);
        self.put("tests", "// @spec:one");
        self.put("law.spec.md", LAW);
    }
    fn package(&self) {
        self.put("law.lean", PROOF);
        fs::create_dir_all(self.dir.join("pkg/sub")).unwrap();
        fs::create_dir(self.dir.join("pkg2")).unwrap();
        self.put(
            "pkg/sub/also.spec.md",
            "Source: ../../a.rs\nDepends: ../../law.spec.md\n## Invariants\n- [other] True holds.\n",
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
    let help = "sdd [--dev] [SUBTREE]  Check drift, rule links and Dafny proofs
                       --dev warns on drift and continues
sdd init [--target rust|python]  Choose a target in an empty directory
sdd test               Build and run current caller tests in temporary directories
sdd pre-commit         Verify staged files and run archived and current tests
sdd --setup            Print the SDD skill and Rust and Python examples
sdd lock               Verify and record declared inputs in sdd.lock
sdd review [--staged] [--base REV] [--replay] [--require-review] [--prompt]
                       Compare with HEAD and optionally run archived tests\n";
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

// @spec:setup @spec:dev
#[test]
fn setup() {
    let repo = Repo::new("setup");
    let guide = repo.run(&["--setup"]);
    assert!(guide.starts_with(include_str!("../../SKILL.md")));
    assert!(!include_str!("../../SKILL.md").contains("price.dfy"));
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    repo.fail(&[], "sdd --setup");
    repo.fail(&["--dev"], "no specs found");
    for file in [
        "principles.md",
        "price.spec.md",
        "price.dfy",
        "price.py",
        "test_price.py",
    ] {
        let (_, block) = guide.split_once(&format!("`{file}`\n```")).unwrap();
        let (_, body) = block.split_once('\n').unwrap();
        repo.put(file, body.split_once("```").unwrap().0);
    }
    let out = repo.command().arg("--dev").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("missing sdd.lock"));
    assert!(!repo.dir.join("sdd.lock").exists());
    repo.run(&["lock"]);
    repo.run(&[]);
    let source = fs::read_to_string(repo.dir.join("price.py")).unwrap();
    repo.put("price.py", &source.replace("# @spec:input", ""));
    repo.fail(&["--dev"], "dedicated comment line");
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
    repo.put("a.rs", SOURCE);
    // @spec:coverage
    repo.fail(&["lock"], "tests:");
    repo.put("tests", r#"note = " @spec:one ""#);
    repo.fail(&["lock"], "missing @spec:one");
    repo.put("a.spec.md", &BASE.replace("tests", "test.py"));
    repo.put("test.py", "note = '''\n# @spec:one\n'''");
    repo.fail(&["lock"], "missing @spec:one");
    repo.put("test.py", "# @spec:one");
    repo.run(&["lock"]);
    repo.put("a.spec.md", a);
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
    repo.put("a.rs", "// @spec:one @spec:two");
    repo.put("tests", "// @spec:one @spec:two");
    repo.run(&["lock"]);
    repo.put("tests", "// @spec:one");
    repo.put("a.spec.md", a);
    repo.run(&["lock"]);
    repo.run(&[]);
    let saved = fs::read_to_string(repo.dir.join("sdd.lock")).unwrap();
    assert!(!saved.contains(repo.dir.to_str().unwrap()));
    repo.put("new file.rs", "unclaimed");
    repo.run(&[]);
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
    repo.fail(&["lock"], "law.dfy:");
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
    repo.fail(&[], "tree differs from sdd.lock: pkg2/bad.spec.md");
    repo.run(&["pkg"]);
    fs::remove_file(repo.dir.join("pkg2/bad.spec.md")).unwrap();
    repo.put("pkg2/notes", "sibling");
    repo.put("pkg/new", "unclaimed");
    repo.run(&["pkg"]);
    fs::remove_file(repo.dir.join("pkg/new")).unwrap();
    fs::remove_file(repo.dir.join("pkg/notes")).unwrap();
    repo.run(&["pkg"]);
    repo.put("pkg/notes", "local");
    repo.put("a.rs", "changed");
    repo.fail(&["pkg"], "tree differs from sdd.lock: a.rs");
    repo.put("a.rs", SOURCE);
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
        failure(&out, "tree differs from sdd.lock: pkg/sub/also.spec.md");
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
    repo.put(
        "a.rs",
        "work in progress\n// @spec:one @spec:same @spec:other",
    );
    for args in [vec!["--dev"], vec!["--dev", "pkg"]] {
        let out = repo.command().args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert_eq!(
            out.stderr,
            b"sdd: warning: tree differs from sdd.lock: a.rs\n"
        );
        assert_eq!(
            out.stdout,
            b"Source and test links checked\nlaw.lean proved same\npkg/sub/also.lean proved other\n"
        );
    }
    assert_eq!(fs::read(repo.dir.join("sdd.lock")).unwrap(), previous);
    repo.fail(&["pkg"], "tree differs from sdd.lock: a.rs");
    repo.put("tests", "missing");
    repo.fail(&["--dev", "pkg"], "a.spec.md: missing @spec:one");
    repo.put("tests", "// @spec:one");
    repo.put("law.lean", "theorem same : False := by sorry");
    repo.fail(&["--dev", "pkg"], "law.lean: Lean failed");
    repo.put("a.rs", SOURCE);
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
    repo.put("a.rs", SOURCE);
    repo.put("tests", "// @spec:one");
    repo.put("a.spec.md", &format!("{BASE}Source: tracked.tmp\n"));
    repo.put("tracked.tmp", "included despite ignore rule");
    repo.put("logo.png", "unrelated");
    repo.git(&["add", "."]);
    repo.put(".gitignore", "*.tmp\n");
    repo.put("ignored.tmp", "not in snapshot");
    repo.git(&["add", ".gitignore"]);
    repo.git(&["commit", "-qm", "fixture"]);

    // Use the committed Git tree as an independent oracle for declared inputs.
    let tree = repo.git(&[
        "ls-tree",
        "-r",
        "--format=%(objectname)  %(path)",
        "HEAD",
        "--",
        "a.rs",
        "a.spec.md",
        "principles.md",
        "tests",
        "tracked.tmp",
    ]);
    let expected = format!("# sdd tree v1\n{tree}");
    assert_eq!(
        repo.run(&["lock"]),
        "Source and test links checked\nupdated sdd.lock\n"
    );
    let lock = repo.dir.join("sdd.lock");
    assert_eq!(fs::read_to_string(&lock).unwrap(), expected);
    repo.git(&["add", "sdd.lock"]);
    repo.git(&["commit", "-qm", "snapshot"]);
    repo.put("ignored.tmp", "ignored change");
    repo.put("logo.png", "redrawn");
    repo.put("untracked.css", "new");
    repo.run(&["lock"]);
    assert_eq!(fs::read_to_string(&lock).unwrap(), expected);
    assert_eq!(
        repo.run(&[]),
        ". matches sdd.lock\nSource and test links checked\n"
    );

    repo.put("a.rs", "two");
    repo.git(&["add", "a.rs"]);
    repo.put("a.rs", "three\n// @spec:one");
    repo.put("new file", "untracked");
    repo.put("tracked.tmp", "changed");
    let out = repo.command().output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stdout, b"");
    assert_eq!(
        out.stderr,
        b"sdd: tree differs from sdd.lock: a.rs, tracked.tmp\n"
    );
    assert_eq!(fs::read_to_string(&lock).unwrap(), expected);
    repo.run(&["lock"]);
    let current = fs::read_to_string(&lock).unwrap();
    for file in ["a.rs", "tracked.tmp"] {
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
    repo.put("a.rs", SOURCE);
    repo.put("tests", "// @spec:one");
    repo.put("notes", "unreferenced");
    repo.git(&["add", "."]);
    repo.run(&["lock"]);
    fs::remove_file(repo.dir.join("notes")).unwrap();
    repo.run(&[]);
    repo.put(
        "unused.spec.md",
        &BASE.replace("one", "second").replace("tests", "second"),
    );
    repo.put("second", "// @spec:second");
    repo.put("a.rs", "// @spec:one @spec:second");
    repo.run(&["lock"]);
    fs::remove_file(repo.dir.join("unused.spec.md")).unwrap();
    repo.fail(&[], "tree differs from sdd.lock: second, unused.spec.md");
    let out = repo.command().arg("--dev").output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        out.stderr,
        b"sdd: warning: tree differs from sdd.lock: second, unused.spec.md\n"
    );
    assert_eq!(out.stdout, b"Source and test links checked\n");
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
        repo.put("a.rs", SOURCE);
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
    repo.put("a.rs", SOURCE);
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
    repo.put("a.rs", SOURCE);
    repo.put("a.spec.md", BASE);
    repo.put("a.rs", "// @spec:one @spec:two");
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
    repo.fail(&["lock"], "ambiguous @spec:one");
    repo.put("b.rs", SOURCE);
    repo.put(
        "b.spec.md",
        &BASE.replace("tests", "other").replace("a.rs", "b.rs"),
    );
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

#[test]
#[allow(
    clippy::literal_string_with_formatting_args,
    reason = "Dafny attribute syntax"
)]
fn dafny_proofs() {
    let repo = Repo::new("dafny_proofs");
    repo.base();
    let valid = "// @mutate Id = n+1\nfunction Id(n:int): int { n }\nlemma same(n:int) ensures Id(n) == n {}";
    repo.put("law.dfy", valid);
    assert!(repo.run(&["lock"]).contains("law.dfy proved same"));
    repo.run(&[]);
    for (broken, reason) in [
        ("method same() ensures 1 + 1 == 2 {}", "top-level lemma"),
        ("lemma same(n:int) ensures n == n {}", "postcondition"),
        ("lemma same() ensures true {}", "postcondition"),
        ("lemma same() ensures 1 + 1 == 2 {}", "postcondition"),
        ("lemma same(n:int) ensures n <= n {}", "postcondition"),
        ("lemma same() ensures false {}", "Dafny build failed"),
        (
            "// lemma same()\nlemma sameExtra() ensures true {}",
            "missing correctness result for same",
        ),
        ("lemma same() {}", "missing correctness result for same"),
        (
            "lemma {:axiom} fake() ensures false\nlemma same() ensures false { fake(); }",
            "Dafny audit",
        ),
        ("include \"other.dfy\"", "include"),
    ] {
        repo.put("law.dfy", broken);
        repo.fail(&["lock"], reason);
    }
    // @spec:mutation
    for (change, reason) in [
        ("", "missing @mutate"),
        ("// @mutate Id = n", "survived"),
        ("// @mutate Id = n+0", "survived"),
        ("// @mutate Id = missing", "invalid mutation"),
        ("// @mutate Id = 1/0", "invalid mutation"),
        ("// @mutate same = false", "unknown mutation target"),
        ("// @mutate Id = n+1\n// @mutate Id = n", "survived"),
        ("// @mutate Id = n; assert false", "invalid mutation"),
    ] {
        repo.put("law.dfy", &valid.replace("// @mutate Id = n+1", change));
        repo.fail(&["lock"], reason);
    }
    repo.put("law.dfy", &format!("// @mutate Other = 0\nfunction Other():int {{ 1 }}\nlemma unrelated() ensures Other()==1 {{}}\n{valid}"));
    repo.fail(&["lock"], "invalid mutation");
    repo.put("law.dfy", "// @mutate Id = n+1\nfunction Id(n:int):int ensures Id(n)==n { n }\nlemma same(n:int) ensures Id(n)==n {}");
    repo.run(&["lock"]);
    repo.put("law.dfy", valid);
    repo.run(&["lock"]);
    repo.run(&[]);
    repo.put("law.lean", PROOF);
    repo.fail(&["lock"], "ambiguous");
}

// @spec:mapping
#[test]
fn source_links() {
    let repo = Repo::new("source_links");
    repo.base();
    repo.put(
        "law.dfy",
        "// @mutate Id = n+1\nfunction Id(n:int): int { n }\nlemma same(n:int) ensures Id(n) == n {}",
    );
    repo.run(&["lock"]);
    let saved = fs::read(repo.dir.join("sdd.lock")).unwrap();
    repo.put("a.rs", "// @spec:one-more @spec:same");
    for args in [vec!["lock"], vec!["--dev"]] {
        repo.fail(&args, "missing source @spec:one");
    }
    assert_eq!(fs::read(repo.dir.join("sdd.lock")).unwrap(), saved);
    repo.put("a.rs", "// @spec:one");
    repo.put("principles.md", "Frozen: law.spec.md same");
    repo.fail(&["lock"], "missing source @spec:same");
    repo.put("a.rs", "// @spec:same");
    repo.put("principles.md", "Frozen: a.spec.md one-more");
    repo.fail(&["lock"], "missing source @spec:one");
    repo.put("principles.md", "Frozen: a.spec.md one");
    repo.run(&["lock"]);
    repo.put("tests", "");
    repo.fail(&["lock"], "missing @spec:one");
    repo.put("principles.md", "Rules");
    repo.put("a.spec.md", &BASE.replace("tests", "./a.rs"));
    repo.put("a.rs", "// @spec:same @spec:one @spec:one");
    repo.fail(&["lock"], "distinct source and test");
    repo.put("a.rs", "// @spec:same @spec:one\n// @spec:one");
    repo.run(&["lock"]);
}

// @spec:compile
#[test]
#[allow(
    clippy::literal_string_with_formatting_args,
    reason = "Dafny attribute syntax"
)]
fn compile_unlinked_dafny() {
    let repo = Repo::new("compile_unlinked");
    repo.put("principles.md", "Rules");
    repo.put("a.spec.md", BASE);
    repo.put("a.rs", SOURCE);
    repo.put("tests", "// @spec:one");
    repo.put(".gitignore", "*-py/\n*.csv\n*.dtr\n");
    let listing = || {
        let mut files: Vec<_> = fs::read_dir(&repo.dir)
            .unwrap()
            .map(|f| f.unwrap().file_name())
            .collect();
        files.sort();
        files
    };
    repo.put("extra file.dfy", "method Main() {}");
    repo.run(&["lock"]);
    let before = listing();
    repo.run(&[]);
    assert_eq!(before, listing());
    // Verification accepts two entry points. Compilation must reject them.
    repo.put(
        "extra file.dfy",
        "method {:main} A() {} method {:main} B() {}",
    );
    repo.run(&[]);
    repo.run(&["lock"]);
    repo.put("a.spec.md", &format!("{BASE}Source: extra file.dfy\n"));
    repo.fail(&["lock"], "extra file.dfy: Dafny build failed");
    assert_eq!(before, listing());
}

// @spec:preserve @spec:workflow
#[test]
fn committed_contracts() {
    let repo = Repo::new("preserve");
    repo.put("principles.md", "Keep IDs");
    repo.put("a.rs", "// @spec:one @spec:two");
    repo.put("a.spec.md", BASE);
    repo.put("tests", "// @spec:one @spec:two");
    repo.run(&["lock"]);
    let lock = fs::read(repo.dir.join("sdd.lock")).unwrap();
    repo.git(&["add", "."]);
    repo.git(&["commit", "-qm", "original"]);
    repo.put("a.spec.md", &BASE.replace("[one]", "[two]"));
    repo.fail(&["lock"], "removed rule [one]");
    assert_eq!(lock, fs::read(repo.dir.join("sdd.lock")).unwrap());
    repo.git(&["add", "a.spec.md"]);
    repo.put("a.spec.md", BASE);
    repo.run(&["review"]);
    let prompt = repo.run(&["review", "--staged", "--prompt"]);
    assert!(prompt.contains("removed rule [one]"));
    assert!(prompt.contains("+- [two] return 1"));
    repo.fail(&["review", "--staged"], "removed rule [one]");
    repo.git(&["commit", "-qm", "changed"]);
    repo.fail(
        &["review", "--base", "HEAD~1", "--staged"],
        "removed rule [one]",
    );
    repo.fail(
        &["review", "--base", "missing"],
        "maintenance review failed",
    );
}

#[test]
fn proof_changes() {
    let repo = Repo::new("proof-changes");
    repo.put("law.spec.md", LAW);
    repo.put(
        "law.dfy",
        "// @mutate Id = 0\nlemma same(n:int)\n  ensures Id(n) == n\n{}",
    );
    repo.git(&["add", "."]);
    repo.git(&["commit", "-qm", "original"]);
    repo.put(
        "law.spec.md",
        &LAW.replace("preserves its input", "is bounded"),
    );
    repo.put(
        "law.dfy",
        "lemma same(n:int)\n  requires n >= 1\n  ensures Id(n) >= 0\n{}",
    );
    let out = repo.command().arg("review").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let msg = String::from_utf8(out.stderr).unwrap();
    for signal in [
        "changed invariant [same]",
        "removed mutation Id",
        "lost ensures",
        "added requires",
    ] {
        assert!(msg.contains(signal), "{msg}");
    }
}

// @spec:review
#[cfg(unix)]
#[test]
fn independent_review() {
    use std::os::unix::fs::PermissionsExt;
    let repo = Repo::new("reviewer");
    repo.put("a.spec.md", BASE);
    repo.git(&["add", "."]);
    repo.git(&["commit", "-qm", "original"]);
    repo.put("a.spec.md", &BASE.replace("[one]", "[two]"));
    let path = repo.dir.join("reviewer");
    let run = || {
        repo.command()
            .env("SDD_REVIEWER", &path)
            .env("SDD_CHANGE_REASON", "rename")
            .arg("review")
            .output()
            .unwrap()
    };
    for reply in ["APPROVE", "REJECT\\nunsafe", "APPROVE\\nverified rename"] {
        repo.put(
            "reviewer",
            &format!(
                "#!/bin/sh\ngrep -q '^a.spec.md: removed rule' || exit 1\nprintf '{reply}\\n'\n"
            ),
        );
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        let out = run();
        assert_eq!(out.status.success(), reply.ends_with("rename"), "{out:?}");
    }
    repo.put("a.spec.md", BASE);
    repo.put("a.rs", "changed");
    repo.fail(
        &["review", "--require-review"],
        "Independent review required",
    );
}

// @spec:replay
#[test]
fn previous_python_suite() {
    let repo = Repo::new("previous");
    repo.put(
        "a.spec.md",
        "Source: a.py\nTest: test_a.py\n- [one] constant\n",
    );
    repo.put("a.py", "value = 1");
    let original = "import unittest, a\nclass T(unittest.TestCase):\n def test_value(self): self.assertEqual(a.value, 1)\n";
    repo.put("test_a.py", original);
    repo.git(&["add", "."]);
    repo.git(&["commit", "-qm", "original"]);
    repo.put("test_a.py", &original.replace("value, 1", "value, 0"));
    repo.put("a.py", "value = 0");
    repo.git(&["add", "."]);
    repo.put("a.py", "value = 1");
    repo.run(&["review", "--replay"]);
    repo.fail(&["review", "--staged", "--replay"], "test_value");
    repo.put("test_a.py", "");
    repo.fail(&["review"], "removed test T.test_value");
    repo.put(
        "test_a.py",
        &original.replace("def test_value", "@unittest.skip('gone')\n def test_value"),
    );
    repo.git(&["add", "."]);
    repo.git(&["commit", "-qm", "all skipped"]);
    repo.fail(&["review", "--replay"], "skipped=1");
}

// @spec:checkpoints
fn check_review_preference(repo: &Repo) {
    let config = fs::read_to_string(repo.dir.join("sdd.toml")).unwrap();
    let settings: Vec<_> = config
        .lines()
        .map(|line| line.split('#').next().unwrap().trim())
        .filter(|line| !line.is_empty())
        .collect();
    assert_eq!(
        settings,
        [
            "[human_review]",
            "plan = false",
            "spec = false",
            "proof = false",
            "integration = false",
            "tests = false",
            "findings = false",
            "lock = false",
            "commit = false",
        ]
    );
    let lock = fs::read_to_string(repo.dir.join("sdd.lock")).unwrap();
    assert!(!lock.contains("  sdd.toml\n"));
    assert!(!repo.dir.join("SKILL.md").exists());
    repo.put("sdd.toml", "[human_review]\nspec = true\nlock = true\n");
    repo.run(&[]);
    assert_eq!(fs::read_to_string(repo.dir.join("sdd.lock")).unwrap(), lock);
}

// @spec:init @spec:caller @spec:reuse
#[cfg(unix)]
#[test]
fn starter_hook() {
    let repo = Repo::new("starter");
    repo.run(&["init", "--target", "python"]);
    check_review_preference(&repo);
    repo.fail(&["init", "--target", "python"], "empty directory");
    assert!(repo.run(&["test"]).contains("Testing test_price.py"));
    let check = repo.command().env_remove("SDD_NO_CACHE").output().unwrap();
    assert!(check.status.success());
    if std::env::var_os("SDD_NO_CACHE").is_none() {
        assert!(String::from_utf8_lossy(&check.stdout).contains("verified (cached)"));
    }
    let fresh = repo.command().env("SDD_NO_CACHE", "1").output().unwrap();
    assert!(fresh.status.success());
    assert!(String::from_utf8_lossy(&fresh.stdout).contains("price.dfy proved pairs"));
    let exe = PathBuf::from(env!("CARGO_BIN_EXE_sdd"));
    let commit = || {
        Command::new("git")
            .current_dir(&repo.dir)
            .env(
                "PATH",
                format!(
                    "{}:{}",
                    exe.parent().unwrap().display(),
                    std::env::var("PATH").unwrap()
                ),
            )
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
                "-c",
                "commit.gpgSign=false",
                "commit",
                "-qm",
                "sample",
            ])
            .output()
            .unwrap()
    };
    repo.git(&["add", "."]);
    let first = commit();
    assert!(first.status.success(), "{first:?}");
    if std::env::var_os("SDD_NO_CACHE").is_none() {
        assert!(
            String::from_utf8_lossy(&first.stderr).contains("verified (cached)"),
            "{first:?}"
        );
    }
    let src = fs::read_to_string(repo.dir.join("price.py")).unwrap();
    repo.put("price.py", &src.replace("core.Price(n)", "n // 2"));
    repo.fail(&["test"], "test_compiled_result");
    repo.run(&["lock"]);
    let partial = commit();
    assert!(
        String::from_utf8_lossy(&partial.stderr).contains("stage all intended changes"),
        "{partial:?}"
    );
    repo.git(&["add", "."]);
    let bypass = commit();
    assert!(!bypass.status.success());
    assert!(
        String::from_utf8_lossy(&bypass.stderr).contains("test_compiled_result"),
        "{bypass:?}"
    );
    repo.put("test_price.py", "# @spec:input");
    repo.fail(&["test"], "Ran 0 tests");
}

// @spec:init
#[test]
fn init_preserves_hooks() {
    let repo = Repo::new("preserve-hook");
    repo.put(".git/hooks/pre-commit", "existing");
    repo.fail(&["init", "--target", "python"], "existing workflow");
    assert_eq!(
        fs::read_to_string(repo.dir.join(".git/hooks/pre-commit")).unwrap(),
        "existing"
    );
    assert!(!repo.dir.join("price.dfy").exists());
}

// @spec:feedback @spec:reuse
#[test]
fn opaque_mutations() {
    let repo = Repo::new("opaque");
    repo.base();
    let body="// @mutate Id = 0\n// @mutate Id = 1\nopaque function Id(n:int):int\n  ensures Id(n)==n\n{ n }\nlemma same(n:int) ensures Id(n)==n {}";
    repo.put("law.dfy", body);
    assert!(repo.run(&["lock"]).contains("Rejected 2 mutation(s)"));
    repo.put("law.dfy", &body.replace("Id = 1", "Id = n"));
    repo.fail(&["lock"], "law.dfy:2: @mutate Id = n");
    repo.fail(&["lock"], "mutation survived");
    repo.put("law.dfy", body);
    repo.put("law.spec.md", &LAW.replace("[same]", "[other]"));
    repo.fail(&["lock"], "missing correctness result for other");
}

// @spec:target @spec:init @spec:caller @spec:replay
#[test]
fn explicit_rust_target() {
    let repo = Repo::new("rust-target");
    for args in [vec!["init"], vec!["init", "--target", "unsupported"]] {
        let o = repo
            .command()
            .args(args)
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(2));
        assert_eq!(repo.git(&["status", "--porcelain"]), "");
        assert!(!repo.dir.join(".git/hooks/pre-commit").exists());
    }
    let msg = repo.run(&["init", "--target", "rust"]);
    check_review_preference(&repo);
    assert!(msg.contains("2 passed"), "{msg}");
    assert_eq!(
        fs::read_to_string(repo.dir.join("sdd.target")).unwrap(),
        "rust\n"
    );
    let lock = fs::read_to_string(repo.dir.join("sdd.lock")).unwrap();
    assert!(lock.contains("  Cargo.toml\n"));
    assert!(lock.contains("  sdd.target\n"));
    assert!(!lock.contains("  .gitignore\n"));
    for name in ["price.py", "test_price.py", "target", "verified_core-rust"] {
        assert!(!repo.dir.join(name).exists());
    }
    repo.git(&["add", "."]);
    repo.git(&["commit", "-qm", "baseline"]);
    let source = fs::read_to_string(repo.dir.join("price.rs")).unwrap();
    repo.put(
        "price.rs",
        &source.replace(
            "verified_core::_module::_default::Price(&n.into()).into()",
            "n / 2",
        ),
    );
    repo.fail(&["test"], "forwards_compiled_result");
    repo.fail(&["review", "--replay"], "forwards_compiled_result");
    repo.put("price.rs", &source);
    repo.put("sdd.target", "unknown");
    repo.fail(&["--dev"], "sdd.target must contain");
}

// @spec:caller
#[test]
fn pre_commit_requires_declared_core() {
    let repo = Repo::new("undeclared_core");
    repo.put("principles.md", "Rules");
    repo.put(
        "a.spec.md",
        "Source: a.py\nTest: test_a.py\n- [one] Return one",
    );
    repo.put("a.py", "# @spec:one");
    repo.put("test_a.py", "# @spec:one\nimport unittest\nclass T(unittest.TestCase):\n def test_one(self): self.assertEqual(1, 1)");
    repo.put("a.dfy", "function One(): int ensures One() == 1 { 0 }");
    repo.run(&["lock"]);
    repo.git(&["add", "."]);
    repo.fail(&["pre-commit"], "declare Source: a.dfy");
    repo.put(
        "a.spec.md",
        "Source: a.py\nSource: a.dfy\nTest: test_a.py\n- [one] Return one",
    );
    repo.fail(&["lock"], "a.dfy: Dafny build failed");
}
