# SDD

Source: src/main.rs
Source: src/tree.rs
Source: Cargo.toml
Source: Cargo.lock
Source: ../Makefile
Source: ../SKILL.md
Test: tests/lifecycle.rs

## Interface

- [local] Run offline using Git for files and Lean for proofs. Run project tests separately.
- [check] `sdd` checks the working directory against its sdd.lock. Report drift by path and exit nonzero on failure.
- [dev] `sdd --dev [SUBTREE]` warns on drift and continues checking the current files with the lock unchanged. Missing inputs, unreadable or invalid locks, coverage gaps, proof failures and changes during verification remain errors.
- [scope] `sdd SUBTREE` checks a directory inside the project against the same lock. Include every file below it and all inputs of selected specs and their transitive dependencies, including shared principles. Require a nonempty selection of specs.
- [tree] `sdd lock` verifies the whole project and atomically records relative paths and Git blob IDs in sdd.lock on success.
- [help] `help`, `--help` and `-h` print usage.
- [usage] Invalid command syntax exits 2 with guidance.

## Verification

- [verify] Require stable inputs throughout verification. Include tracked and nonignored regular files below the working directory except sdd.lock. Require all inputs inside that set.
- [order] Visit dependencies once before dependents. Resolve Source, Test and Depends relative to their spec. Require Source or Depends and reject cycles.
- [principles] Use the nearest nonempty principles.md up to the Git root. An empty file is an error.
- [coverage] Require unique, nonempty `- [id] rule` entries and a standalone `@spec:id` in declared Test files for each ordinary rule.
- [invariants] Under `## Invariants`, link each ID to a same-named theorem in the sibling NAME.lean.
- [proofs] Check each selected proof file once with Lean. Require complete proofs using only propext, Classical.choice and Quot.sound as axioms.

## Invariants

- [globalDrift] Changing the principles fingerprint invalidates each checked scope that uses it.
- [restored] Restoring all selected fingerprints restores clean status.
