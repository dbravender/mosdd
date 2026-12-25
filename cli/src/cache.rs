//! Private success receipts for self-contained proofs. Cache errors mean a cold check.
use super::{env, fs, Command, Path, PathBuf, Result, Stdio, Write};
use std::fmt::Write as _;

fn collect(dir: &Path, paths: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let item = entry?;
        let file = item.path();
        if item.file_type()?.is_dir() {
            collect(&file, paths)?;
        } else if !matches!(
            file.extension().and_then(|v| v.to_str()),
            Some("txt" | "log")
        ) {
            paths.push(file);
        }
    }
    Ok(())
}

fn hash(data: &[u8]) -> Result<String> {
    let mut child = Command::new("git")
        .args(["hash-object", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    child.stdin.take().ok_or("missing pipe")?.write_all(data)?;
    let out = child.wait_with_output()?;
    let id = std::str::from_utf8(&out.stdout)?.trim();
    if !out.status.success()
        || !matches!(id.len(), 40 | 64)
        || !id.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err("cannot fingerprint proof".into());
    }
    Ok(id.to_owned())
}

// @spec:reuse
pub struct Cache {
    dir: PathBuf,
    key: String,
}

impl Cache {
    #[cfg(unix)]
    pub fn new(rust: bool) -> Result<Self> {
        use std::os::unix::fs::{DirBuilderExt, MetadataExt};
        if env::var_os("MOSDD_NO_CACHE").is_some() {
            return Err("disabled".into());
        }
        let uid = Command::new("id").arg("-u").output()?;
        let user = std::str::from_utf8(&uid.stdout)?.trim().parse::<u32>()?;
        let dir = env::temp_dir()
            .canonicalize()?
            .join(format!("mosdd-proofs-{user}"));
        if dir.starts_with(env::current_dir()?) {
            return Err("cache inside checkout".into());
        }
        if !dir.try_exists()? {
            fs::DirBuilder::new().mode(0o700).create(&dir)?;
        }
        let m = dir.symlink_metadata()?;
        if !m.is_dir() || m.uid() != user || m.mode() & 0o077 != 0 {
            return Err("untrusted cache".into());
        }
        let path = env::var_os("PATH").ok_or("missing PATH")?;
        let dafny = env::split_paths(&path)
            .map(|d| d.join("dafny"))
            .find(|p| p.is_file())
            .ok_or("no dafny")?
            .canonicalize()?;
        let root = dafny.parent().ok_or("missing tool directory")?;
        if !root.join("DafnyCore.dll").is_file() || !root.join("z3/bin").is_dir() {
            return Err("unbundled solver".into());
        }
        let mut files = vec![env::current_exe()?];
        collect(root, &mut files)?;
        files.sort();
        let mut settings: Vec<_> = env::vars_os()
            .filter(|(k, _)| {
                [
                    "DAFNY", "DOTNET", "Z3", "COMPlus", "LD_", "DYLD_", "CARGO_", "RUST",
                ]
                .iter()
                .any(|p| k.to_string_lossy().starts_with(p))
            })
            .collect();
        settings.sort();
        let mut key = format!("{rust}:{}:{settings:?}", dafny.display());
        if rust {
            for cmd in ["rustc", "cargo"] {
                let result = Command::new(cmd).arg("-vV").output()?;
                if !result.status.success() {
                    return Err("cannot identify Rust tools".into());
                }
                key.push_str(std::str::from_utf8(&result.stdout)?);
            }
        }
        for batch in files.chunks(128) {
            let out = Command::new("git")
                .args(["hash-object", "--no-filters", "--"])
                .args(batch)
                .output()?;
            if !out.status.success() {
                return Err("cannot fingerprint tools".into());
            }
            write!(key, "{batch:?}{}", std::str::from_utf8(&out.stdout)?)?;
        }
        Ok(Self {
            dir,
            key: hash(key.as_bytes())?,
        })
    }

    #[cfg(not(unix))]
    pub fn new(_: bool) -> Result<Self> {
        Err("private cache unsupported".into())
    }

    pub fn receipt(&self, path: &Path, ids: &[String]) -> Result<PathBuf> {
        let mut data = format!("{}:{}:{ids:?}\0", self.key, path.display()).into_bytes();
        data.extend(fs::read(path)?);
        Ok(self.dir.join(hash(&data)?))
    }
}
