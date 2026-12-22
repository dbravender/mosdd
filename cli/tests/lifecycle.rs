use std::{fs, path::PathBuf, process::Command};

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
    fn run(&self, ok: bool, args: &[&str]) -> String {
        let out = Command::new(env!("CARGO_BIN_EXE_sdd"))
            .current_dir(&self.dir)
            .env("HOME", &self.dir)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.success(), ok, "{args:?} {out:?}");
        String::from_utf8(out.stdout).unwrap()
    }
    fn put(&self, path: &str, content: &str) {
        fs::write(self.dir.join(path), content).unwrap();
    }
    fn lock(&self, ok: bool) -> String {
        self.run(ok, &["lock"])
    }
    fn check(&self, ok: bool) {
        self.run(ok, &[]);
    }
    fn scoped(&self, ok: bool) -> String {
        self.run(ok, &["pkg"])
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

#[test]
fn coverage_and_drift() {
    let repo = Repo::new("coverage_and_drift");
    // @spec:help
    let help = repo.run(true, &["help"]);
    for flag in ["--help", "-h"] {
        assert_eq!(repo.run(true, &[flag]), help);
    }
    assert!(help.contains("sdd [--dev] [SUBTREE]"));
    // @spec:local @spec:verify @spec:tree @spec:check
    repo.check(false);
    repo.lock(false);
    repo.put("Makefile", "test:\n\ttouch ran\n");
    repo.put("principles.md", "Project rule");
    let a = BASE;
    repo.put("a.spec.md", a);
    repo.put("a.rs", "one");
    // @spec:coverage
    repo.lock(false);
    repo.put("tests", "// @spec:one-more");
    repo.lock(false);
    repo.put("tests", "// @spec:one");
    for bad in [
        "- missing",
        "- [one] duplicate",
        "- [two] ",
        "  - [two] uncovered",
    ] {
        repo.put("a.spec.md", &format!("{a}{bad}"));
        repo.lock(false);
    }
    repo.put("a.spec.md", &format!("{a}  - [two] indented"));
    repo.put("tests", "// @spec:one @spec:two");
    repo.lock(true);
    repo.put("tests", "// @spec:one");
    repo.put("a.spec.md", a);
    repo.lock(true);
    repo.check(true);
    let saved = fs::read_to_string(repo.dir.join("sdd.lock")).unwrap();
    assert!(!saved.contains(repo.dir.to_str().unwrap()));
    repo.put("new file.rs", "unclaimed");
    repo.check(false);
    fs::remove_file(repo.dir.join("new file.rs")).unwrap();
    repo.put("tests", "// missing marker");
    repo.lock(false);
    assert_eq!(
        fs::read_to_string(repo.dir.join("sdd.lock")).unwrap(),
        saved
    );
    repo.put("tests", "// @spec:one");
    repo.check(true);
    assert!(!repo.dir.join("ran").exists());
}

#[test]
fn proofs() {
    let repo = Repo::new("proofs");
    repo.base();
    // @spec:invariants @spec:proofs
    repo.lock(false);
    repo.put("law.lean", "theorem other : True := trivial");
    repo.lock(false);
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
        repo.put("law.lean", broken);
        repo.lock(false);
    }
    repo.put(
        "law.lean",
        "theorem same {α : Type u} (a : α) : id a = a := rfl",
    );
    repo.lock(true);
    repo.put("law.lean", PROOF);
    repo.put("law.spec.md", &LAW.replace("same", "bad.id"));
    repo.lock(false);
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
    repo.lock(true);
    let original = fs::read(repo.dir.join("sdd.lock")).unwrap();
    {
        let writer = fs::File::open(&repo.dir).unwrap();
        writer.try_lock().unwrap();
        repo.lock(false);
        assert_eq!(fs::read(repo.dir.join("sdd.lock")).unwrap(), original);
    }
    for args in [vec![], vec!["--dev"], vec!["lock"]] {
        let result = Command::new(env!("CARGO_BIN_EXE_sdd"))
            .current_dir(&repo.dir)
            .env("SDD_TEST_EDIT", "yes")
            .args(args)
            .output()
            .unwrap();
        assert!(!result.status.success());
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
    let all = repo.lock(true);
    assert_eq!(all.matches("law.lean proved same").count(), 1);
    let report = repo.scoped(true);
    assert!(
        report.find("law.lean proved same").unwrap()
            < report.find("sub/also.lean proved other").unwrap()
    );
    repo.run(true, &["./pkg/sub/"]);
    for bad in ["pkg2", "..", "missing", "a.rs"] {
        repo.run(false, &[bad]);
    }
    repo.put("pkg2/notes", "changed");
    repo.put("pkg2/bad.spec.md", "broken");
    repo.check(false);
    repo.scoped(true);
    fs::remove_file(repo.dir.join("pkg2/bad.spec.md")).unwrap();
    repo.put("pkg2/notes", "sibling");
    repo.put("pkg/new", "unclaimed");
    repo.scoped(false);
    fs::remove_file(repo.dir.join("pkg/new")).unwrap();
    fs::remove_file(repo.dir.join("pkg/notes")).unwrap();
    repo.scoped(false);
    repo.put("pkg/notes", "local");
    repo.put("a.rs", "changed");
    repo.scoped(false);
    repo.put("a.rs", "one");
    let a = BASE;
    for dep in ["missing", "law"] {
        repo.put("a.spec.md", &format!("{a}Depends: {dep}.spec.md"));
        repo.lock(false);
        repo.scoped(false);
    }
    repo.put("a.spec.md", a);
}

#[test]
fn development_mode() {
    let repo = Repo::new("development_mode");
    repo.base();
    repo.package();
    repo.lock(true);
    // @spec:dev
    let previous = fs::read(repo.dir.join("sdd.lock")).unwrap();
    repo.put("sdd.lock", "# sdd tree v1\nbroken\n");
    repo.run(false, &["--dev"]);
    fs::write(repo.dir.join("sdd.lock"), &previous).unwrap();
    let dev = |ok| {
        let out = Command::new(env!("CARGO_BIN_EXE_sdd"))
            .current_dir(&repo.dir)
            .args(["--dev", "pkg"])
            .output()
            .unwrap();
        assert_eq!(out.status.success(), ok, "{out:?}");
        assert!(String::from_utf8(out.stderr)
            .unwrap()
            .contains("warning: tree differs from sdd.lock"));
        String::from_utf8(out.stdout).unwrap()
    };
    repo.put("a.rs", "work in progress");
    repo.run(true, &["--dev"]);
    let output = dev(true);
    assert!(output.contains("proved other"));
    assert!(!output.contains("matches sdd.lock"));
    assert_eq!(fs::read(repo.dir.join("sdd.lock")).unwrap(), previous);
    repo.scoped(false);
    repo.put("tests", "missing");
    dev(false);
    repo.put("tests", "// @spec:one");
    repo.put("law.lean", "theorem same : False := by sorry");
    dev(false);
    repo.put("a.rs", "one");
    repo.put("law.lean", "theorem same : True := trivial");
    repo.scoped(false);
}

#[test]
fn principles_and_paths() {
    let repo = Repo::new("principles_and_paths");
    repo.base();
    repo.package();
    repo.lock(true);
    let a = BASE;
    // @spec:principles
    repo.put("principles.md", "New rule");
    repo.scoped(false);
    repo.put("principles.md", " ");
    repo.lock(false);
    fs::remove_file(repo.dir.join("principles.md")).unwrap();
    repo.lock(false);
    repo.put("principles.md", "Project rule");
    repo.scoped(true);
    repo.check(true);
    repo.put("pkg/principles.md", "Local rule");
    repo.lock(true);
    fs::remove_file(repo.dir.join("pkg/principles.md")).unwrap();
    repo.run(false, &["pkg/sub"]);
    // @spec:paths
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        repo.put(".gitignore", "pkg/principles.md\nalias\n");
        repo.put("alt", "Another policy");
        repo.lock(true);
        symlink("../alt", repo.dir.join("pkg/principles.md")).unwrap();
        repo.check(false);
        repo.scoped(false);
        repo.lock(false);
        fs::remove_file(repo.dir.join("pkg/principles.md")).unwrap();
        symlink("pkg", repo.dir.join("alias")).unwrap();
        repo.run(false, &["alias"]);
        repo.put("a.spec.md", &format!("{a}Source: alias/notes"));
        repo.lock(false);
        repo.put("a.spec.md", &format!("{a}Test: alias/../tests"));
        repo.lock(false);
    }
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
