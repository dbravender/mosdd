# SDD

Source: src/main.rs
Source: src/tree.rs
Source: src/audit.lean
Source: Cargo.toml
Source: Cargo.lock
Source: ../Makefile
Source: ../.gitattributes
Source: ../prek.toml
Source: ../README.md
Source: ../SKILL.md
Test: tests/lifecycle.rs
Test: src/tests.rs
Test: tests/mutations.rs

## Intent

Help reviewers spot when a change leaves a requirement without a test link or a checked proof, and see which files changed since the last review.

## Interface

- [local] Check file snapshots, test links and Lean proofs offline. Project tests run separately.
- [check] `sdd` checks the working directory against its sdd.lock. Report each changed path once in sorted order. Exit 0 on success, 1 for verification errors. Write progress to stdout and diagnostics to stderr.
- [dev] `sdd --dev [SUBTREE]` warns on initial drift, including unstaged deletions, and continues verification without updating the lock. All other checks remain strict.
- [scope] `sdd SUBTREE` checks a directory inside the project against the same lock. Include every file below it and all inputs of selected specs and their transitive dependencies, including shared principles. Select the same specs even when Git treats pathspecs literally. Require a nonempty selection of specs. If discovery fails, report drift within the requested directory alongside the discovery error.
- [tree] `sdd lock` verifies the whole project and atomically records the current files on success. After `# sdd tree v1`, write one Git blob ID, two spaces and the relative path per line, sorted by path.
- [help] `help`, `--help` and `-h` print usage.
- [usage] Invalid command syntax exits 2 with guidance.

## Verification

- [format] Require canonical lock rows with unique relative paths and consistent lowercase Git object IDs. Reject malformed locks even in development mode.
- [verify] Assume stable inputs during verification. Reject differences between the initial and final snapshots. Include tracked files present on disk and untracked nonignored files below the working directory except sdd.lock. Require all inputs inside that set.
- [paths] Use regular project files reached through directories inside the project. Reject symbolic links along the path.
- [stableLock] Allow one writer at a time. Before success or replacement, require the original lock contents or continued absence.
- [order] Visit dependencies once before dependents. Require relative paths for Source, Test and Depends and resolve them from their spec. Require Source or Depends and reject cycles.
- [principles] Require the nearest principles.md within the project and Git boundary to contain text.
- [coverage] Read indented rules and headings, including tabs. Require unique, nonempty `- [id] rule` entries and a standalone `@spec:id` in declared Test files for each ordinary rule. Among selected specs sharing a Test file, each ordinary rule ID must be unique.
- [invariants] Under `## Invariants`, link each ID to a same-named theorem declared in the sibling NAME.lean.
- [proofs] Lean checks each selected file once using only the installed toolchain and the freshly compiled candidate. Ignore ambient LEAN_PATH. Accept polymorphic theorems. Allow only propext, Classical.choice and Quot.sound as transitive axioms.

## Invariants

- [globalDrift] Changing the principles fingerprint invalidates each checked scope that uses it.
- [restored] Restoring all selected fingerprints restores clean status.
