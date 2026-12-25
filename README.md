# SDD

The [skill](SKILL.md) recovers and implements Markdown specs. The [Rust CLI](cli/) checks which inputs changed, links rules to source and tests and checks Dafny proofs. All examples now use Dafny. The CLI still accepts older Lean projects.

Cargo runs Dafny on [SDD’s own core](cli/sdd.dfy) and compiles the generated Rust directly from Cargo’s build directory. Those functions decide per-path drift, dependency visits, source and test coverage, mutation evidence and rule loss. Rust supplies the facts, walks the graph, parses files and verifier logs, and reports errors. The proofs assume those inputs are accurate. Lean is only used for legacy project compatibility.

## Use

An optional [`## Intent` section](trials/viterbi/decoder.spec.md#intent) explains why a feature matters. Reviewers use it to judge whether the rules capture the intended outcome.

Put Git and Dafny 4.11.0 on PATH before running `cargo install --locked --path cli` from the project root. Legacy Lean verification executes project code, so use a trusted checkout or an isolated environment. Keep inputs stable while SDD runs. Its before-and-after checks cannot detect temporary changes that are restored during verification.

```sh
sdd init                    # Choose a language interactively, with no default
sdd init --target rust      # Start a Rust library in an empty directory
sdd init --target python    # Start the Python example instead
sdd test                    # Build and run current caller tests
sdd pre-commit              # Check a fully staged project
sdd --setup                 # Print the skill and a complete example without writing files
sdd                         # Check the whole project locally or in CI
sdd trials/inventory        # Check one directory and its dependencies
sdd --dev trials/inventory  # Warn on drift and check work in progress
sdd lock                    # Review against HEAD, verify and update the lock
sdd review --staged --replay # Check the index and rerun earlier caller tests
```

`sdd init` creates an example with an executable Dafny core, native wrapper, spec, tests, principles and initial lock. It initializes Git if needed and installs a local hook without replacing existing hooks. Adapt the example before committing. Run `sdd test`, run `sdd lock`, review and stage the files including the lock. The hook never stages changes. It compares the actual staged and working bytes, runs strict verification, reviews changes and runs archived and current suites. Only after strict verification does it rebuild temporary test bindings without repeating the proof. In another clone install a hook running `sdd pre-commit`. These commands run project code. Use a trusted checkout or external isolation.

### Human checkpoints

Both starters create `sdd.toml` in the project root. Commit this file to share a preference. Each developer uses the shared [SDD skill](SKILL.md) or the guide printed by `sdd --setup`. Initialization installs a local Git hook and leaves skill installation to the developer.

```toml
[human_review]
spec = true
findings = true
```

This example asks for approval of the spec and any review findings. Other pauses stay off. Choose any combination of `plan`, `spec`, `proof`, `integration`, `tests`, `findings`, `lock` and `commit`. All default to false. For final sign-off alone, set only `lock = true`. Users can also request one-off checkpoints in conversation.

These checkpoints guide the agent. The CLI does not collect approvals. Changing this preference alone does not invalidate proofs. Independent review and verification still apply regardless of these preferences.

### Targets

Noninteractive initialization requires a target. SDD records it in `sdd.target` and checks the file in every scope. Existing projects without this file retain the historical Python build behavior. Only the Python example and Python test suites require a Python interpreter.

The Rust starter uses Cargo and Dafny’s Rust backend with determinism enforced. The binding accepts an `i64` and rejects negative values with `None`. Each Rust `Test:` file names a Cargo integration test matching the filename stem. SDD builds `verified_core-rust` beside the caller in a temporary copy. To use Cargo directly, generate the ignored dependency first.

```sh
dafny build -t:rs --enforce-determinism -o verified_core price.dfy
cargo test
```

SDD runs Cargo offline. On a new machine, use the command above in a trusted scratch directory to populate Cargo’s cache if runtime crates are missing. Rebuild the generated crate after changing the Dafny source when using Cargo directly. `sdd test` always does this automatically.

In a Git project, run `sdd --setup` for a worked example. Run `sdd --dev` before the first lock to check the links, proofs and mutations without writing files. Strict checks still require a lock.

Start with `principles.md` and a [spec](cli/sdd.spec.md). Use spec-relative paths for `Source`, `Test` and `Depends`. Start a dedicated comment line with `//`, `#` or `--` and place space-separated `@spec:id` markers beside the implementation of every rule and invariant in a declared `Source` file. Put a separate marker in a declared `Test` file for each ordinary rule. When one file serves both roles, use distinct lines. A shared marker must belong to only one selected spec. The Rust marker scanner skips quoted strings and multiline string contents in Python examples. It does not validate Python syntax. Other languages use a line convention and require review for multiline strings. Reviewers check what the marked code actually does. For each invariant, write a top-level lemma with the same ID and an explicit postcondition in a sibling `.dfy` file. See [SDD’s executable core](cli/sdd.dfy). Run unit tests separately to check implementation behavior.

The nearest `principles.md` can preserve historical submissions with `Frozen: path/to/name.spec.md id1 id2`. The path is project-relative and exact. Only the listed ordinary source links are exempt. All test links, invariant links and proofs remain mandatory. Review changes to these exceptions alongside contract changes.

SDD caches successful self-contained Dafny checks in a private directory under the system temporary directory. The key includes the absolute source path, contents, invariant IDs, CLI binary, standalone Dafny distribution including bundled Z3, resolved tool paths and tool settings. Edits to callers and tests still go through drift, mapping and applicable review and test checks. The cache holds success receipts only. Use `SDD_NO_CACHE=1 sdd` for an independent cold check, particularly in CI or anywhere the user cache is untrusted. Missing cache support triggers normal verification.

On a cache miss SDD runs `dafny audit` and the selected `dafny build` in fresh temporary directories for each sibling invariant proof and declared Dafny input. To verify a standalone file, declare it with `Source:`. The scope must contain at least one spec. SDD discards generated files after each check. It requires an empty audit report and a passing `(correctness)` row per ID in Dafny 4.11’s CSV log. SDD checks Dafny’s parsed output for a top-level lemma and screens out postconditions consisting only of literal true, arithmetic without letters or direct reflexive comparisons. Semantic tautologies and unrelated facts still require review. Keep proofs self-contained. The prototype rejects the word `include` even in comments and strings. A legacy `.lean` sibling uses the original theorem and axiom checks with `LEAN_PATH` ignored. Providing both siblings is an error.

Every Dafny file with spec invariants needs at least one mutation. Choose a plausible wrong answer that still meets the obvious bounds. For example, a function counting complete pairs can return zero for every input and still satisfy an upper bound.

```dafny
// @spec:pairs
// @mutate Price = 0
function Price(n: nat): nat { n / 2 }

lemma pairs(n: nat)
  ensures 2 * Price(n) <= n < 2 * Price(n) + 2
{}
```

SDD checks up to two mutations concurrently. If a direct postcondition fails on the target, that provides the witness. Otherwise SDD checks the full mutant for an invariant failure. SDD replaces a top-level executable function or predicate body, including opaque declarations, in a fresh copy of Dafny’s printed program for each directive. Use one expression on a single line without braces, comments or semicolons. Each mutant must fail verification on a postcondition of the target or a named invariant. A surviving mutant, invalid expression or timeout fails the check. SDD never runs the mutants. The minimum applies per file. Reviewers still need to challenge each distinct risk, including new behavior added to an existing file. See the [retest](trials/libraries/retest/README.md) for examples of defects that survived.

For new projects, put the core logic in the executable Dafny definition. Compile it for the application and test the generated code through its callers. For a checked Python entry point, see [payments.allocate](trials/money/payments.py) and run `make test-money`. For a separate model, see [inventory](trials/inventory/inventory.dfy) and the [test adapter](trials/model.py). The CLI checks Python compilation and proofs. Build the actual application target and run integration tests separately.

Review the postconditions and assumptions against the prose. Verification covers the Dafny code. For separately written implementations such as the Rust CLI, correspondence to the model remains a review and testing obligation.

Review changes before running `sdd lock`, then commit `sdd.lock`. The lock covers tracked or nonignored specs, their explicit `Source:` and `Test:` files, transitive `Depends:` specs, sibling invariant proofs, applicable `principles.md` files and `sdd.target` when present. Declare every relevant input, including build configuration. SDD does not infer imports. Unrelated edits leave the lock unchanged. Run `sdd lock` once to migrate an older whole-tree lock. Use paths without symlinks. A subtree check includes shared principles and all declared inputs of its specs and dependencies. It requires at least one spec in the directory tree.

## Maintenance review

`sdd lock` compares the working tree against HEAD before replacing the lock. The commit hook repeats the comparison against the Git index, including deletions. The first commit has no previous suites to replay. In CI use `sdd review --base REV` with a trusted previous commit available locally. Keep the ordinary `sdd` check for lock consistency and proofs.

**SDD EVALUATION REQUIRED** identifies removed IDs, changed or demoted invariants, lost Rust and Python test names, removed or changed mutations, lost Dafny postconditions and new preconditions on existing declarations. Restore the coverage or explain the intended change in `SDD_CHANGE_REASON` and arrange independent review. A new lock cannot waive this check. The comparison uses syntax. It can flag equivalent rewrites and miss changes to helper definitions, multiline expressions or a test body. See the [payment study](trials/longitudinal/README.md).

```sh
sdd review --staged --prompt   # Inspect the request without running tests or a model
sdd review --staged --replay   # Run in a trusted or isolated checkout
```

Set `SDD_REVIEWER` outside the checkout to the absolute path of a trusted executable that starts a fresh reviewer. It receives the rationale, findings and project diff on stdin. Only exit zero with `APPROVE` on its own first line and an explanation below accepts the review. Rejections, timeouts and missing approvals block the change. A configured reviewer sees every changed snapshot, including untracked nonignored files for working-tree review. Use an offline reviewer for private code. There is no bundled model, network client or identity check. In CI protect the executable, environment and comparison baseline from changes by the author. Use `--require-review` to fail closed when no reviewer is configured even for unflagged edits.

Replay runs the baseline commit’s declared Cargo or Python unittest suites against candidate files in temporary directories. It builds the sibling Dafny core for the selected target when applicable. Without specs it looks for test_*.py and a single adjacent Dafny core. A shared suite runs once with the first declaring spec in path order. Legacy Lean suites need separate replay. An empty, entirely skipped or failing suite blocks the commit. Temporary directories protect the checkout from generated files. They provide no sandbox. Use trusted projects or external isolation, especially in CI. For standalone review run current tests and any additional suites separately.

For a new project using prek, install prek and add a local hook that runs `sdd review --staged --replay` with `pass_filenames = false` and `always_run = true`, followed by strict `sdd` verification. Run `prek install` in each clone. Commit hooks can be bypassed locally, so repeat checks in CI.

## This repository

Implement tooling only in Rust, per [principles.md](principles.md). Make and prek launch the Rust commands. Preserve other languages in examples, their test fixtures and formal models. The repository test checks source file types outside the trials directory. Review any new files in trials for compliance.

Use LF line endings for text files. SDD hashes working-tree bytes, so Git line-ending conversions can invalidate the lock. The Makefile checks for CRLF and mixed endings before verification or locking.

Run `prek install` from this directory once per clone. For every SDD commit, prek runs staged review and replay followed by `make core` for formatting, strict Clippy, full-tree verification and Rust tests. Stage all nonignored SDD files intended for the commit and the updated lock. Untracked nonignored SDD files block the hook. Run `make check` for the full tree. Run `make test` separately for this project’s Rust, Go and Python tests. After intentional changes run `make lock` and review the diff. Requires Git, prek, Rust 1.89+ with Cargo, Go 1.26, Python 3.10+, Dafny 4.11.0, Lean 4.19 for the CLI compatibility tests, Make and shasum.

The core tests run the compiled CLI in temporary Git repositories and fuzz both parsers with a fixed seed. `make test` also rebuilds the CLI with eight deliberate defects, including a substitution that makes the generated drift function always report a match. Each must fail its designated regression test.

[Trials and results](trials/README.md)
