use super::{discover, files, Result};
use std::{collections::BTreeSet, env, fs, io::Write, path::Path, process::Command};

const LOCK: &str = "sdd.lock";
const HEADER: &str = "# sdd tree v1\n";

fn snapshot(scope: &Path, extra: &BTreeSet<String>) -> Result<String> {
    let mut paths = files(".")?;
    paths.retain(|p| Path::new(p).starts_with(scope) || extra.contains(p));
    paths.remove(LOCK);
    let mut record = HEADER.to_owned();
    let paths: Vec<_> = paths.into_iter().collect();
    for batch in paths.chunks(128) {
        for p in batch {
            if p.contains(['\n', '\r'])
                || !fs::symlink_metadata(p)
                    .map_err(|e| format!("{p}: {e}"))?
                    .is_file()
            {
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
            record.push_str(&format!("{id}  {p}\n"));
        }
    }
    Ok(record)
}

#[derive(PartialEq)]
pub enum Mode {
    Strict,
    Dev,
    Lock,
}

pub fn check(mode: Mode, dir: &str) -> Result<()> {
    let root = env::current_dir()?;
    let target = Path::new(dir)
        .canonicalize()
        .map_err(|e| format!("{dir}: {e}"))?;
    if !target.is_dir() || !target.starts_with(&root) {
        return Err(format!("expected a directory inside the project: {dir}").into());
    }
    let scope = target.strip_prefix(&root)?;
    let scoped = !scope.as_os_str().is_empty();
    // Find shared inputs before hashing, then validate the graph inside the snapshot interval.
    let mut extra = BTreeSet::new();
    if scoped {
        let graph = discover(&files("*.spec.md")?, scope)?;
        // A removed nearer policy can silently change which principles apply.
        extra = graph.policies;
        for input in graph.inputs {
            let path = input
                .canonicalize()
                .map_err(|e| format!("{}: {e}", input.display()))?;
            extra.insert(super::display(&path));
        }
    }
    let before = snapshot(scope, &extra)?;
    if mode != Mode::Lock {
        let contents = fs::read_to_string(LOCK)
            .map_err(|e| format!("{LOCK}: {e}. Run sdd lock to record the project"))?;
        let rows = contents
            .strip_prefix(HEADER)
            .filter(|s| !s.is_empty() && s.ends_with('\n'))
            .ok_or("invalid sdd.lock")?;
        let mut saved = HEADER.to_owned();
        let mut previous = "";
        for line in rows.lines() {
            let (hash, path) = line.split_once("  ").ok_or("invalid sdd.lock")?;
            if !matches!(hash.len(), 40 | 64)
                || !hash.bytes().all(|b| b.is_ascii_hexdigit())
                || path <= previous
            {
                return Err("invalid sdd.lock".into());
            }
            previous = path;
            if Path::new(path).starts_with(scope) || extra.contains(path) {
                saved.push_str(line);
                saved.push('\n');
            }
        }
        if saved != before {
            let old: BTreeSet<_> = saved.lines().collect();
            let new: BTreeSet<_> = before.lines().collect();
            let changes: BTreeSet<_> = old
                .symmetric_difference(&new)
                .map(|line| line.split_once("  ").map_or(*line, |(_, p)| p))
                .collect();
            let message = format!(
                "tree differs from {LOCK}: {}",
                changes.into_iter().collect::<Vec<_>>().join(", ")
            );
            if mode == Mode::Strict {
                return Err(message.into());
            }
            eprintln!("sdd: warning: {message}");
        } else {
            println!("{dir} matches {LOCK}");
        }
    } else if Path::new(LOCK).try_exists()? && !fs::read_to_string(LOCK)?.starts_with(HEADER) {
        return Err("refusing to overwrite unrelated sdd.lock".into());
    }

    let tracked: BTreeSet<_> = before
        .lines()
        .filter_map(|line| line.split_once("  ").map(|(_, p)| p.to_owned()))
        .collect();
    let graph = discover(&tracked, scope)?;
    graph.coverage()?;
    for input in &graph.inputs {
        if !tracked.contains(
            input
                .canonicalize()
                .map_err(|e| format!("{}: {e}", input.display()))?
                .strip_prefix(&root)?
                .to_str()
                .ok_or("invalid path")?,
        ) {
            return Err(format!("input outside checked tree: {}", input.display()).into());
        }
    }
    println!("Test links checked");
    graph.check_proofs()?;
    if before != snapshot(scope, &extra)? {
        return Err("tree changed during verification".into());
    }
    if mode == Mode::Lock {
        let tmp = format!("{LOCK}.{}.tmp", std::process::id());
        fs::File::create_new(&tmp)?.write_all(before.as_bytes())?;
        fs::rename(tmp, LOCK)?;
        println!("updated {LOCK}");
    }
    Ok(())
}
