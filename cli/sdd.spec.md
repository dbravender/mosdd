# SDD

Source: src/main.rs
Source: src/tree.rs
Source: src/audit.lean
Source: Cargo.toml
Source: Cargo.lock
Source: ../Makefile
Source: ../prek.toml
Source: ../README.md
Source: ../SKILL.md
Test: tests/lifecycle.rs

## Interface

- [local] Check file snapshots, test links and Lean proofs offline. Project tests run separately.
- [check] `sdd` checks the working directory against its sdd.lock. Report drift by path and exit nonzero on failure.
- [dev] `sdd --dev [SUBTREE]` treats initial snapshot drift as a warning. All other checks remain strict.
- [scope] `sdd SUBTREE` checks a directory inside the project against the same lock. Include every file below it and all inputs of selected specs and their transitive dependencies, including shared principles. Require a nonempty selection of specs.
- [tree] `sdd lock` verifies the whole project and atomically records relative paths and Git blob IDs in sdd.lock on success.
- [help] `help`, `--help` and `-h` print usage.
- [usage] Invalid command syntax exits 2 with guidance.

## Verification

- [verify] Require stable inputs throughout verification. Include tracked and nonignored regular files below the working directory except sdd.lock. Require all inputs inside that set.
- [paths] Use regular project files reached through directories inside the project. Reject symbolic links along the path.
- [stableLock] Allow one writer at a time. Before success or replacement, require the original lock contents or continued absence.
- [order] Visit dependencies once before dependents. Resolve Source, Test and Depends relative to their spec. Require Source or Depends and reject cycles.
- [principles] Require the nearest principles.md within the project and Git boundary to contain text.
- [coverage] Read rules and headings regardless of indentation. Require unique, nonempty `- [id] rule` entries and a standalone `@spec:id` in declared Test files for each ordinary rule.
- [invariants] Under `## Invariants`, link each ID to a same-named theorem declared in the sibling NAME.lean.
- [proofs] Lean checks each selected file once. Accept polymorphic theorems. Allow only propext, Classical.choice and Quot.sound as transitive axioms.

## Invariants

- [globalDrift] Changing the principles fingerprint invalidates each checked scope that uses it.
- [restored] Restoring all selected fingerprints restores clean status.
