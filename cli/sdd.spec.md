# SDD

Source: src/main.rs
Source: src/tree.rs
Source: Cargo.toml
Source: Cargo.lock
Source: ../Makefile
Source: ../SKILL.md
Test: tests/lifecycle.rs

## Project

- [local] Run deterministically offline. External tools are Git for files and Lean for proofs.
- [bootstrap] `init [NAME.spec.md]` creates shared principles at the Git root or current directory. Preserve existing files.
- [init] A supplied filename creates an editable spec. Resolve Source, Test and Depends relative to it. Require Source or Depends.
- [principles] Track the nearest principles.md up to the Git root. Require nonempty content.

## Verification

Commands with optional SPEC select its dependency tree or, by default, all Git-visible specs under the current directory in sorted order.

- [coverage] `coverage SPEC` requires present inputs and unique, nonempty `- [id] rule` entries. Report each ordinary rule missing a standalone `@spec:id` in declared Test files.
- [invariants] Under `## Invariants`, link each ID to a same-named theorem in the sibling NAME.lean and track that file.
- [proofs] `prove [SPEC]` requires invariants. Check each proof file once with Lean. Require complete proofs using only propext, Classical.choice and Quot.sound as axioms.
- [verify] `verify [SPEC]` requires a nonempty selection, coverage, valid proofs for all invariants and stable inputs throughout. Only successful verification writes local checkpoints, for the target if supplied or all selected specs.
- [drift] `status [SPEC]` reports unverified, changed or clean against local checkpoints and identifies changed or missing inputs.
- [order] `build [SPEC]` lists affected specs once, dependencies first. Include transitive changes even after a dependency is reverified. Validate dependencies and reject cycles before printing.

## Project snapshot

Both commands require a nonempty spec tree, coverage, valid proofs and unchanged files throughout.

- [tree] `lock` replaces sdd.lock on success. Record relative paths and Git blob IDs for tracked and nonignored regular files below the working directory except sdd.lock. Require all inputs inside that set.
- [check] `check` compares the tree with sdd.lock independently of local checkpoints. Report drift and exit nonzero.

## Interface

- [help] `help`, `--help`, `-h` and bare `sdd` print identical usage and succeed.
- [usage] Invalid invocations exit 2 with plain-text guidance for the caller.

## Invariants

- [globalDrift] Changing the principles fingerprint invalidates each clean module that uses it.
- [restored] Restoring all verified input fingerprints restores clean status.
