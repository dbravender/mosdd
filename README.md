# SDD

The [skill](SKILL.md) recovers and implements Markdown specs. The [Rust CLI](cli/) checks which inputs changed, links rules to tests and checks Lean proofs.

## Use

An optional [`## Intent` section](trials/viterbi/decoder.spec.md#intent) explains why a feature matters. Reviewers use it to judge whether the rules capture the intended outcome.

Install with `cargo install --locked --path cli`. Run from the project root. Lean executes project code, so use a trusted checkout or an isolated environment. Keep inputs stable while SDD runs. Its before-and-after checks cannot detect temporary changes that are restored during verification.

```sh
sdd                         # Check the whole project locally or in CI
sdd trials/inventory        # Check one directory and its dependencies
sdd --dev trials/inventory  # Warn on drift and check work in progress
sdd lock                    # Verify and record the whole project
```

Start with `principles.md` and a [spec](cli/sdd.spec.md). Use spec-relative paths for `Source`, `Test` and `Depends`. Link each ordinary rule to a test with `@spec:id`. Keep those IDs distinct across specs sharing a test file. Each invariant names a theorem in the sibling `.lean` file. Run unit tests separately to check implementation behavior. Lean checks the theorems in the model. Keep proof files self-contained apart from toolchain imports. SDD ignores `LEAN_PATH` so stale compiled dependencies cannot supply proofs.

Review changes before running `sdd lock`, then commit `sdd.lock`. It records tracked and nonignored regular files except itself. Use paths without symlinks. A subtree check includes shared principles and all declared inputs of its specs and dependencies. It requires at least one spec in the directory tree.

## This repository

Use LF line endings for text files. SDD hashes working-tree bytes, so Git line-ending conversions can invalidate the lock. The Makefile checks for CRLF and mixed endings before verification or locking.

Run `prek install` from this directory once per clone. For every SDD commit, prek runs `make core` for formatting, strict Clippy, full-tree verification and Rust tests. Stage all nonignored SDD files intended for the commit and the updated lock. Untracked nonignored SDD files block the hook. Run `make check` for the full tree. Run `make test` separately for this project’s Rust, Go and Python tests. After intentional changes run `make lock` and review the diff. Requires Git, Rust 1.89+ with Cargo, Go 1.26, Python 3.10+, Lean 4.19 with `Lean.Util.CollectAxioms` and `Lean.Elab.Command`, Make and shasum.

The core tests run the compiled CLI in temporary Git repositories and fuzz both parsers with a fixed seed. `make test` also rebuilds the CLI with seven deliberate defects. Each must fail its designated regression test.

[Trials and results](trials/README.md)
