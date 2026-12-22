use super::{discover, files, Result};
use std::{collections::BTreeSet, env, fs, io::Write, path::Path, process::Command};

const LOCK: &str = "sdd.lock";
const HEADER: &str = "# sdd tree v1\n";

fn snapshot() -> Result<String> {
    let mut paths = files(".")?;
    paths.remove(LOCK);
    let mut record = HEADER.to_owned();
    let paths: Vec<_> = paths.into_iter().collect();
    for batch in paths.chunks(128) {
        for p in batch {
            if p.contains(['\n', '\r']) || !fs::symlink_metadata(p)?.is_file() {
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

pub fn check(update: bool, cmd: &[&str]) -> Result<()> {
    let before = snapshot()?;
    if !update {
        let saved = fs::read_to_string(LOCK).map_err(|e| format!("{LOCK}: {e}"))?;
        if saved != before {
            let old: BTreeSet<_> = saved.lines().collect();
            let new: BTreeSet<_> = before.lines().collect();
            let changes: BTreeSet<_> = old
                .symmetric_difference(&new)
                .map(|line| line.split_once("  ").map_or(*line, |(_, p)| p))
                .collect();
            return Err(format!(
                "tree differs from {LOCK}: {}",
                changes.into_iter().collect::<Vec<_>>().join(", ")
            )
            .into());
        }
    } else if Path::new(LOCK).try_exists()? && !fs::read_to_string(LOCK)?.starts_with(HEADER) {
        return Err("refusing to overwrite unrelated sdd.lock".into());
    }
    let graph = discover(None)?;
    if graph.modules.is_empty() {
        return Err("no specs found".into());
    }
    if !graph.gaps.is_empty() {
        return Err(graph.gaps.join("\n").into());
    }
    let root = env::current_dir()?;
    let tracked: BTreeSet<_> = before
        .lines()
        .filter_map(|line| line.split_once("  ").map(|(_, p)| root.join(p)))
        .collect();
    for input in graph.modules.values().flat_map(|m| m.inputs.keys()) {
        if !tracked.contains(
            &input
                .canonicalize()
                .map_err(|e| format!("{}: {e}", input.display()))?,
        ) {
            return Err(format!("input outside checked tree: {}", input.display()).into());
        }
    }
    if !graph.proofs.is_empty() {
        graph.check_proofs()?
    }
    if let Some((program, args)) = cmd.split_first() {
        if !Command::new(program).args(args).status()?.success() {
            return Err("tests failed".into());
        }
    }
    if before != snapshot()? {
        return Err("tree changed during verification".into());
    }
    if update {
        let tmp = format!("{LOCK}.{}.tmp", std::process::id());
        fs::File::create_new(&tmp)?.write_all(before.as_bytes())?;
        fs::rename(tmp, LOCK)?;
        println!("updated {LOCK}");
    } else {
        println!("tree matches {LOCK}");
    }
    Ok(())
}
