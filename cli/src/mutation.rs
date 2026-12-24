//! Challenge the verified program without executing a mutant.
use super::{fs, Command, Path, Result};

// @spec:feedback
fn declaration(line: &str) -> Option<&str> {
    let line = line.strip_prefix("opaque ").unwrap_or(line);
    let mut rest = ["function ", "predicate ", "lemma "]
        .iter()
        .find_map(|kind| line.strip_prefix(kind))?;
    while let Some(attr) = rest.strip_prefix("{:") {
        rest = attr.split_once('}')?.1.trim_start();
    }
    rest.split(['(', '<']).next()
}

// Dafny 4.11 --print removes comments and places outer braces at column zero.
fn replace_body(parsed: &str, target: &str, expr: &str) -> Result<(String, usize)> {
    if expr.is_empty()
        || expr.contains(['{', '}', ';'])
        || expr.contains("//")
        || expr.contains("/*")
        || expr.contains("*/")
    {
        return Err("invalid mutation: expected a single expression".into());
    }
    let mut offset = 0;
    for line in parsed.split_inclusive('\n') {
        offset += line.len();
        if !line.starts_with("lemma ") && declaration(line) == Some(target) {
            let rest = &parsed[offset..];
            let start = rest.find("{\n").ok_or("missing function body")?;
            if !rest[..start].lines().all(|l| l.starts_with(' ')) {
                return Err("unexpected Dafny function header".into());
            }
            let start = offset + start + 2;
            let end = parsed[start..]
                .find("\n}")
                .ok_or("unterminated function body")?;
            let prefix = &parsed[..start];
            return Ok((
                format!("{prefix}  {expr}{}", &parsed[start + end..]),
                prefix.lines().count() + 1,
            ));
        }
    }
    Err(format!("unknown mutation target {target}: use a top-level function or predicate").into())
}

fn rejected(program: &str, log: &str, csv: &str, target: &str, ids: &[String]) -> bool {
    let mut owner = "";
    for (index, line) in program.lines().enumerate() {
        if !line.starts_with(' ') {
            owner = declaration(line).unwrap_or("");
        }
        // Dafny logs function postconditions under well-formedness.
        let kind = if owner == target {
            "well-formedness"
        } else {
            "correctness"
        };
        if line.starts_with("  ensures ")
            && super::Core::Witness(
                owner == target,
                ids.iter().any(|id| id == owner),
                csv.lines()
                    .any(|r| r.starts_with(&format!("{owner} ({kind}),Failed,"))),
                log.lines().any(|r| {
                    r.contains(&format!("mutant.dfy({},", index + 1))
                        && r.contains("Related location: this is the postcondition")
                }),
            )
        {
            return true;
        }
    }
    false
}

fn challenge(parsed: &str, ids: &[String], dir: &Path, line: &str) -> Result<()> {
    let (name, expr) = line
        .split_once('=')
        .ok_or("invalid mutation: use Name = expression")?;
    let target = name.trim();
    let (program, changed) = replace_body(parsed, target, expr.trim())?;
    fs::create_dir(dir)?;
    fs::write(dir.join("mutant.dfy"), &program)?;
    // A failed target postcondition is sufficient. A passing target says nothing about its callers.
    let direct = parsed
        .lines()
        .skip_while(|l| declaration(l) != Some(target))
        .skip(1)
        .take_while(|l| l.starts_with(' '))
        .any(|l| l.starts_with("  ensures "));
    for focused in [true, false] {
        if focused && !direct {
            continue;
        }
        let csv = if focused { "target.csv" } else { "all.csv" };
        let mut cmd = Command::new("dafny");
        cmd.current_dir(dir)
            .args(["verify", "--verification-time-limit", "45", "--cores", "2"]);
        if focused {
            cmd.arg(format!("--filter-symbol={target}."));
        }
        let out = cmd
            .arg(format!("--log-format=csv;LogFileName={csv}"))
            .arg("mutant.dfy")
            .output()?;
        let log = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        if log.contains("timed out") || log.contains("time out") {
            return Err(format!("mutation timed out after the original verified. Simplify the proof or isolate expensive assertions. A timeout cannot establish detection.\n{log}").into());
        }
        if out.status.success() {
            if focused {
                continue;
            }
            return Err(format!(
                "mutation survived: {line}. Strengthen the contract or named invariant."
            )
            .into());
        }
        let location = format!("mutant.dfy({changed},");
        if out.status.code() != Some(4)
            || log.lines().any(|row| {
                row.starts_with(&location)
                    && row.contains("): Error:")
                    && !row.contains("a postcondition could not be proved")
            })
        {
            return Err(format!(
                "invalid mutation: use a defined, type-correct expression in {target}.\n{log}"
            )
            .into());
        }
        if rejected(
            &program,
            &log,
            &fs::read_to_string(dir.join(csv))?,
            target,
            if focused { &[] } else { ids },
        ) {
            return Ok(());
        }
        if !focused {
            return Err(format!("invalid mutation: expected a target or invariant postcondition failure. Add an exact ensures clause directly to {target}. A failed helper precondition does not count.\n{log}").into());
        }
    }
    Err("mutation check incomplete".into())
}

// @spec:mutation
pub fn check(src: &str, parsed: &str, ids: &[String], dir: &Path) -> Result<()> {
    let jobs: Vec<_> = src
        .lines()
        .enumerate()
        .filter_map(|(i, s)| {
            s.trim()
                .strip_prefix("// @mutate ")
                .map(|line| (i + 1, line))
        })
        .collect();
    if jobs.is_empty() {
        return Err("missing @mutate: add // @mutate Function = wrong_expression".into());
    }
    for batch in jobs.chunks(2) {
        std::thread::scope(|scope| -> Result<()> {
            let workers: Vec<_> = batch
                .iter()
                .map(|&(number, line)| {
                    scope.spawn(move || {
                        challenge(parsed, ids, &dir.join(number.to_string()), line)
                            .map_err(|e| format!("{number}: @mutate {line}\n{e}"))
                    })
                })
                .collect();
            for worker in workers {
                worker.join().map_err(|_| "mutation worker failed")??;
            }
            Ok(())
        })?;
    }
    println!("Rejected {} mutation(s)", jobs.len());
    Ok(())
}
