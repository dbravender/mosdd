use super::{checked_path, discover, files, Result};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    fmt::Write as _,
    fs,
    io::{self, Write},
    path::Path,
    process::Command,
};

const LOCK: &str = "mosdd.lock";
const HEADER: &str = "# mosdd tree v1\n";

// @spec:tree @spec:verify
fn snapshot(scope: &Path, extra: &BTreeSet<String>) -> Result<String> {
    let mut paths = files()?;
    paths.retain(|p| {
        extra.contains(p) || (p.ends_with(".spec.md") && Path::new(p).starts_with(scope))
    });
    paths.remove(LOCK);
    let mut record = HEADER.to_owned();
    let paths: Vec<_> = paths.into_iter().collect();
    for batch in paths.chunks(128) {
        for p in batch {
            if p.contains(['\n', '\r']) || !checked_path(Path::new(p))?.is_file() {
                return Err(format!("expected a regular file: {p}").into());
            }
        }
        let out = Command::new("git")
            .args(["hash-object", "--no-filters", "--"])
            .args(batch)
            .output()?;
        let hashes = std::str::from_utf8(&out.stdout)?;
        if !out.status.success() || hashes.lines().count() != batch.len() {
            return Err(format!("hash-object: {}", String::from_utf8_lossy(&out.stderr)).into());
        }
        for (id, p) in hashes.lines().zip(batch) {
            writeln!(record, "{id}  {p}")?;
        }
    }
    Ok(record)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Strict,
    Dev,
    Lock,
}

fn read_lock() -> Result<Option<String>> {
    match fs::symlink_metadata(LOCK) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
        Ok(meta) if meta.is_file() => Ok(Some(fs::read_to_string(LOCK)?)),
        Ok(_) => Err("expected a regular mosdd.lock".into()),
    }
}

// @spec:scope @spec:format
pub fn selected_lock(contents: &str, scope: &Path, extra: &BTreeSet<String>) -> Result<String> {
    let rows = contents
        .strip_prefix(HEADER)
        .filter(|s| !s.is_empty() && s.ends_with('\n'))
        .ok_or("invalid mosdd.lock")?;
    let mut saved = HEADER.to_owned();
    let mut previous = "";
    let mut width = None;
    for line in rows.split_terminator('\n') {
        let (hash, path) = line.split_once("  ").ok_or("invalid mosdd.lock")?;
        if !matches!(hash.len(), 40 | 64)
            || *width.get_or_insert(hash.len()) != hash.len()
            || !hash
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            || path == LOCK
            || path.contains(['\r', '\0'])
            || path.split('/').any(|part| matches!(part, "" | "." | ".."))
            || path <= previous
        {
            return Err("invalid mosdd.lock".into());
        }
        previous = path;
        if scope.as_os_str().is_empty()
            || extra.contains(path)
            || (path.ends_with(".spec.md") && Path::new(path).starts_with(scope))
        {
            saved.push_str(line);
            saved.push('\n');
        }
    }
    Ok(saved)
}

// @spec:check @spec:dev @spec:globalDrift @spec:restored
fn compare(
    contents: &str,
    before: &str,
    scope: &Path,
    extra: &BTreeSet<String>,
    dir: &str,
    mode: Mode,
) -> Result<()> {
    fn rows(snapshot: &str) -> BTreeMap<&str, &str> {
        snapshot
            .lines()
            .skip(1)
            .filter_map(|line| line.split_once("  ").map(|(hash, path)| (path, hash)))
            .collect()
    }
    let saved = selected_lock(contents, scope, extra)?;
    let old = rows(&saved);
    let new = rows(before);
    let changes: BTreeSet<_> = old
        .keys()
        .chain(new.keys())
        .copied()
        .filter(|path| {
            let a = old.get(path);
            let b = new.get(path);
            !super::Core::Clean(a.is_some(), b.is_some(), a == b)
        })
        .collect();
    if changes.is_empty() {
        println!("{dir} matches {LOCK}");
        return Ok(());
    }
    let message = format!(
        "tree differs from {LOCK}: {}",
        changes.into_iter().collect::<Vec<_>>().join(", ")
    );
    if mode == Mode::Strict {
        return Err(message.into());
    }
    eprintln!("mosdd: warning: {message}");
    Ok(())
}

// @spec:stableLock @spec:verify @spec:scope
pub fn check(mode: Mode, dir: &str) -> Result<()> {
    let root = env::current_dir()?;
    let target = checked_path(Path::new(dir))?;
    if !target.is_dir() {
        return Err(format!("expected a directory inside the project: {dir}").into());
    }
    // The directory stays in place when mosdd.lock is atomically replaced.
    let _writer = if mode == Mode::Lock {
        let guard = fs::File::open(&root)?;
        guard
            .try_lock()
            .map_err(|e| format!("cannot lock project: {e}"))?;
        Some(guard)
    } else {
        None
    };
    let original = read_lock()?;
    let scope = target.strip_prefix(&root)?;
    // Discover before hashing, then validate the graph inside the snapshot interval.
    let graph = match discover(&files()?, scope) {
        Ok(graph) => graph,
        Err(error) => {
            if mode != Mode::Lock {
                if let Some(contents) = &original {
                    // A broken spec can still report drift against previously locked local inputs.
                    let local_paths = contents
                        .lines()
                        .filter_map(|line| line.split_once("  "))
                        .filter(|(_, path)| Path::new(path).starts_with(scope))
                        .map(|(_, path)| path.to_owned())
                        .collect();
                    let local = snapshot(scope, &local_paths)?;
                    if let Err(drift) = compare(contents, &local, scope, &local_paths, dir, mode) {
                        return Err(format!("{drift}\n{error}").into());
                    }
                }
            }
            return Err(error);
        }
    };
    let mut extra = graph.policies;
    extra.extend(graph.inputs.iter().map(|p| super::display(p)));
    let before = snapshot(scope, &extra)?;
    if mode != Mode::Lock {
        if let Some(contents) = original.as_deref() {
            compare(contents, &before, scope, &extra, dir, mode)?;
        } else if mode == Mode::Dev {
            eprintln!(
                "mosdd: warning: missing mosdd.lock. Checking without a baseline. See mosdd --setup."
            );
        } else {
            return Err("missing mosdd.lock. See mosdd --setup for a new project. Run mosdd lock to record the project".into());
        }
    } else if original.as_ref().is_some_and(|s| !s.starts_with(HEADER)) {
        return Err("refusing to overwrite unrelated mosdd.lock".into());
    }

    let tracked: BTreeSet<_> = before
        .lines()
        .filter_map(|line| line.split_once("  ").map(|(_, p)| p.to_owned()))
        .collect();
    let graph = discover(&tracked, scope)?;
    graph.coverage()?;
    for input in &graph.inputs {
        if !tracked.contains(&super::display(input)) {
            return Err(format!("input outside checked tree: {}", input.display()).into());
        }
    }
    println!("Source and test links checked");
    if mode == Mode::Lock {
        super::review(&[])?;
    }
    graph.check_proofs()?;
    if before != snapshot(scope, &extra)? || graph != discover(&tracked, scope)? {
        return Err("tree changed during verification".into());
    }
    if mode == Mode::Lock {
        let tmp = format!("{LOCK}.{}.tmp", std::process::id());
        let mut file = fs::File::create_new(&tmp)?;
        let publish = || -> Result<()> {
            file.write_all(before.as_bytes())?;
            drop(file);
            if read_lock()? != original {
                return Err("mosdd.lock changed during verification".into());
            }
            fs::rename(&tmp, LOCK)?;
            Ok(())
        };
        if let Err(err) = publish() {
            let _ = fs::remove_file(tmp);
            return Err(err);
        }
        println!("updated {LOCK}");
    } else if read_lock()? != original {
        return Err("mosdd.lock changed during verification".into());
    }
    Ok(())
}
