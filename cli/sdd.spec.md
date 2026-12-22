# sdd

Source: src/main.rs
Source: src/tree.rs
Source: Cargo.toml
Source: Cargo.lock
Source: ../Makefile
Source: ../SKILL.md
Test: tests/lifecycle.rs

A local Rust CLI with no external crates. The same inputs and verification state produce the same plan.

- [local] Never launch an agent, interpret a spec as a command, or use the network. For invariants run the local Lean checker. Run only test programs explicitly supplied after `--`, passing arguments literally in the caller's directory.
- [init] `init NAME.spec.md` creates an editable example without overwriting anything. Each spec needs a Source or Depends line. Ordinary rules require Test lines. Paths are relative to the spec. Dependencies name other specs.
- [coverage] `coverage SPEC` reports each ordinary top-level `- [id] rule` without a matching whitespace-delimited `@spec:id` in a declared test file. Fail for gaps, missing tests, empty rules, duplicate IDs or unlabelled bullets. Links alone prove no behavior.
- [drift] `status [SPEC]` reports unverified, changed or clean per module, identifying changed inputs since successful verification, including missing files. Restoring identical bytes restores clean status. Keep local fingerprints outside tracked source.
- [order] `build [SPEC]` prints only specs needing work, dependencies first, once each. Include transitive dependents of changed inputs, even after the dependency is reverified. A target selects its prerequisite tree. Without a target use all nonignored Git specs under the current directory in sorted order. Reject cycles and missing dependencies before printing a plan.
- [verify] `verify SPEC -- PROGRAM [ARGS...]` requires coverage and present inputs throughout the tree. Save a checkpoint for SPEC only after a successful command and identical before/after inputs. A failure must not advance the checkpoint.
- [invariants] Under `## Invariants`, each bullet names a property with a simple identifier. Track the sibling NAME.lean automatically. Coverage requires a matching theorem declaration instead of a test marker. An invariant-only spec can use Depends in place of Source.
- [proofs] `prove [SPEC]` checks the named theorems throughout the dependency tree without checkpointing. Without a target use build discovery, checking each proof file once and skipping specs without invariants. Fail if no invariants exist. Verification does this before tests. Fail on missing Lean, missing theorems, proof holes or axioms outside propext, Classical.choice and Quot.sound. Ordinary specs need no prover.
- [principles] Consult the closest nonempty principles.md from the spec directory up to the Git root. Track it for every module. Missing or blank principles block verification. An edit during tests prevents checkpointing.
- [bootstrap] Both `init` and `init NAME.spec.md` create shared principles if absent, preserving existing text. Default to the Git root or the working directory outside Git.

- [tree] From the Git project directory, `lock -- PROGRAM [ARGS...]` records the tested tree in sdd.lock for commit. Include tracked and nonignored regular files below the working directory except the lock, including new files. Use relative paths and Git blob IDs. Reject unsupported entries, trees without specs and inputs outside the tree.
- [check] `check` compares the tree with sdd.lock without local checkpoints. Fail on drift, missing links or failed proofs. Run tests only with `-- PROGRAM [ARGS...]`. Local and CI checks use the same command. Both lock and check reject changes to covered files during verification. Only a successful lock replaces the record.

- [help] `help`, `--help`, `-h` and no arguments print identical help and succeed. Unknown commands exit 2 with readable usage. Render errors as plain text with actual line breaks.
- [usage] An incomplete `verify` exits 2 without running tests or writing a checkpoint. Leave stdout empty and print only this guidance to stderr.

```text
sdd verify needs a spec and a test command.

  Example     sdd verify auth.spec.md -- cargo test
  Whole tree  sdd check
```

## Invariants

- [globalDrift] Changing the shared principles fingerprint invalidates each clean module that uses it.
- [restored] Restoring all verified input fingerprints restores clean status.
