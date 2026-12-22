# SDD

The [skill](SKILL.md) recovers and implements Markdown specs. The [Rust CLI](cli/) checks which inputs changed, links rules to tests and checks Lean proofs.

## Use

Install with `cargo install --locked --path cli`. Run `sdd init auth.spec.md` in a Git project. Edit `principles.md` and the spec. Link rules to tests with `@spec:id`. Under `## Invariants`, each ID names a theorem in the sibling `.lean` file.

- `sdd build` lists affected specs in dependency order.
- `sdd verify` checks rule links and Lean proofs, then saves local checkpoints. Use `sdd verify auth.spec.md` to target one spec.
- `sdd lock` checks coverage and proofs, then records the tree. Review and commit `sdd.lock`.
- `sdd check` checks the tree against the lock, checks coverage and runs Lean proofs.

Run lock and check from the same project directory. They cover the contents of all tracked and nonignored files below it except `sdd.lock`. Ignore generated output. Run project tests separately.

Use `$sdd compound` in Codex to distill a spec to its current behavior while preserving rule IDs and invariants.

## This repository

Run `make check` here locally and in CI. Run `make test` separately for this project’s Rust, Go and Python tests. After intentional changes run `make lock` and review the diff. Requires Git, Rust/Cargo, Go 1.26, Python 3.10+, Lean 4.19, Make and shasum.

[Trials and results](trials/README.md)
