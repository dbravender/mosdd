# SDD

The [skill](SKILL.md) recovers and implements Markdown specs. The [Rust CLI](cli/) checks which inputs changed, links rules to tests and checks Lean proofs.

## Use

Install with `cargo install --locked --path cli`. Run `sdd init auth.spec.md` in a Git project. Edit `principles.md` and the spec. Link rules to tests with `@spec:id`. Under `## Invariants`, each ID names a theorem in the sibling `.lean` file.

- `sdd build` lists affected specs in dependency order.
- `sdd verify auth.spec.md -- cargo test` records a local checkpoint after proofs and tests pass.
- `sdd lock -- cargo test` records the tested tree. Review and commit `sdd.lock`.
- `sdd check -- cargo test` checks the tree, proofs and tests locally or in CI. Without a test command it skips tests.

Run lock and check from the same project directory. They cover the contents of all tracked and nonignored files below it except `sdd.lock`. Ignore generated output. Use your project's test command in place of `cargo test`.

## This repository

Run `make check` here locally and in CI. After intentional changes run `make lock` and review the diff. Requires Git, Rust/Cargo, Go 1.26, Lean 4.19, Make and shasum.

[Trials and results](trials/README.md)
