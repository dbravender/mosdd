# SDD

Source: build.rs
Source: sdd.dfy
Source: src/main.rs
Source: src/setup.md
Source: src/cache.rs
Source: src/init.rs
Source: src/review.rs
Source: src/caller.rs
Source: src/mutation.rs
Source: src/tree.rs
Source: src/audit.lean
Source: Cargo.toml
Source: Cargo.lock
Source: ../Makefile
Source: examples/repo.rs
Source: ../.gitattributes
Source: ../prek.toml
Source: ../README.md
Source: ../SKILL.md
Test: tests/lifecycle.rs
Test: src/tests.rs
Test: tests/mutations.rs
Test: tests/commit.rs

## Intent

Help reviewers compare formal contracts with human intent, see which behavior is proved or tested, and identify changes since the last review. The skill guides that review and the CLI checks drift, source and test links and proofs.

## Interface

- [tooling] Keep project tooling Rust-only. Reject new executable scripts and non-Rust tooling source in the repository check. Preserve the example and proof exceptions in principles.md.
- [binding] Cargo must verify and translate sdd.dfy to Rust and compile its output into the CLI. Substituting an always-clean result must hide drift from the CLI and fail the existing drift test.
- [local] Implement the CLI entirely in Rust. Invoke Python only for Python examples. Check file snapshots, source and test links and Dafny or legacy Lean proofs offline. Project tests run separately.
- [check] `sdd` checks the working directory against its sdd.lock. Report each changed path once in sorted order. Exit 0 on success, 1 for verification errors. Write progress to stdout and diagnostics to stderr.
- [setup] `sdd --setup` prints the embedded skill with a working example without touching project files. Keep the example out of the default skill. Point new projects to it and give actionable fixes for missing markers, missing lemma results and invalid mutations.
- [checkpoints] Both starters create a project-root sdd.toml with independent human_review booleans for plan, spec, proof, integration, tests, findings, lock and commit. All default to false. The shared skill pauses only at enabled, applicable checkpoints and asks for clarification on invalid settings. The CLI does not collect approvals or treat this preference as a proof input. Keep the skill shared.
- [init] In an empty directory or empty Git root, `sdd init --target rust` or `sdd init --target python` creates the chosen Dafny project from the setup example, installs a read-only pre-commit hook, tests the compiled binding and records the first lock. Never replace existing files or hooks. Run `sdd pre-commit` to require the staged bytes including the lock to match the worktree. Verify that snapshot before rebuilding bindings for archived and current tests without repeating proof work.
- [target] Require an explicit choice of Rust or the Python example. Prompt only in an interactive terminal. Missing or unsupported targets exit 2 without modifying files. Record the selection in sdd.target, check it in every scope and cache key, and build Rust with determinism enforced. Older unconfigured projects retain their existing compilation behavior. Rust projects must work without a Python interpreter.
- [caller] `sdd test` builds the sibling Dafny core outside the checkout and runs declared current Cargo tests or example unittest suites. Reject missing, empty or failing suites. Before skipping verification in pre-commit, require the caller core in the verified lock. The starter must test substitution through the public API.
- [dev] `sdd --dev [SUBTREE]` warns on a missing initial lock or initial drift, including unstaged deletions, and continues verification without updating the lock. All other checks remain strict.
- [scope] `sdd SUBTREE` checks a directory inside the project against the same lock. Select specs below it, their transitive Depends: specs and their verification inputs. Ignore unrelated files even inside the selected directory. Select the same specs even when Git treats pathspecs literally. Require a nonempty selection of specs. If discovery fails, report drift within the requested directory alongside the discovery error.
- [tree] `sdd lock` atomically records only discovered specs, their Source: and Test: files, transitive Depends: inputs, sibling invariant proofs, applicable principles.md and configured sdd.target after verification. Require explicit declarations for other inputs. Never infer imports. After `# sdd tree v1`, write one Git blob ID, two spaces and the relative path per line, sorted by path.
- [help] `help`, `--help` and `-h` print usage.
- [usage] Invalid command syntax exits 2 with guidance.

## Maintenance

- [preserve] Before replacing the lock, compare the working tree with HEAD. Also support an explicit baseline and staged review. Flag deleted rules, changed or demoted invariants, removed Rust or Python test names, lost mutations, and changed Dafny guarantees or additional preconditions on existing declarations. Fail closed on unreadable snapshots.
- [review] For flagged losses require a rationale and approval with an explanation from a separately configured reviewer. Provide the previous and candidate changes as data. Run a configured reviewer for other changes as well. Support requiring it for all changes. Never choose a reviewer from project files.
- [replay] On explicit replay run archived Rust and Python test suites against the candidate in temporary directories, compiling the applicable Dafny core for the selected language. A failing, missing or empty suite blocks approval. Do not run project tests during ordinary lock or verification.
- [workflow] Run staged review and replay from the repository pre-commit hook. For missing evaluations identify the affected guarantees, say SDD EVALUATION REQUIRED and print the command to inspect the request. The prompt alone cannot approve a change. Keep ordinary strict verification offline and read-only.

## Verification

- [format] Require canonical lock rows with unique relative paths and consistent lowercase Git object IDs. Reject malformed locks even in development mode.
- [verify] Assume stable inputs during verification. Reject differences between the initial and final snapshots. Every selected input must be tracked or nonignored, present and distinct from sdd.lock. Unrelated file changes must leave the lock unchanged.
- [paths] Use regular project files reached through directories inside the project. Reject symbolic links along the path.
- [stableLock] Allow one writer at a time. Before success or replacement, require the original lock contents or continued absence.
- [order] Visit dependencies once before dependents. Require relative paths for Source, Test and Depends and resolve them from their spec. Require Source or Depends and reject cycles.
- [principles] Require the nearest principles.md within the project and Git boundary to contain text.
- [mapping] Require a standalone `@spec:id` in a declared Source for each rule and invariant, independently of test and proof links. Use dedicated marker lines beginning with //, # or -- followed by space-separated markers. Ignore inline tokens and assignments. In Python require actual comments, excluding multiline string contents. A shared Source and Test file needs two distinct marker lines for an ordinary rule. Reject ambiguous marker ownership across selected specs. The nearest principles.md may list frozen ordinary IDs as `Frozen: project/relative.spec.md id ...`. Only those exact source links are exempt.
- [coverage] Read indented rules and headings, including tabs. Require unique, nonempty `- [id] rule` entries and a standalone `@spec:id` in declared Test files for each ordinary rule. Among selected specs sharing a Test file, each ordinary rule ID must be unique.
- [invariants] Under `## Invariants`, require a passing Dafny correctness result named exactly after each ID in sibling NAME.dfy. Require a top-level lemma with an explicit postcondition beyond literal true, numeric constants or direct reflexive comparisons. Review semantic adequacy separately. Accept a same-named theorem in legacy NAME.lean instead. Reject ambiguous siblings.
- [compile] On a cache miss compile each selected .dfy file for its selected target once in an isolated temporary directory. Compile declared Dafny inputs and sibling invariant proofs. Skip undeclared standalone files. Leave no generated files in the checkout on success or failure.
- [mutation] For each Dafny file proving invariants, require one or more standalone // @mutate Name = expression lines. Independently replace only the body of that executable top-level function or predicate in a temporary copy. Each mutation must break a postcondition of the target or a named invariant. Reject survivors, invalid replacements, timeouts and unrelated failures.
- [proofs] On a cache miss verify each selected Dafny file once during compilation, reject include directives and require an empty Dafny audit report. Lean checks each legacy file once using only the installed toolchain and the freshly compiled candidate. Ignore ambient LEAN_PATH. Accept polymorphic theorems. Allow only propext, Classical.choice and Quot.sound as transitive axioms.

- [reuse] Reuse only successful self-contained Dafny proof checks for identical source, invariant IDs, verifier binary, toolchain and settings. Cache outside the checkout. Keep snapshot, mapping, maintenance review and test checks independent. Recheck on cache failure or SDD_NO_CACHE=1.
- [feedback] Accept opaque mutation targets. Check independent mutations with bounded parallelism and report errors in source order with file, directive line, outcome and retry guidance. A direct target postcondition failure suffices. Otherwise check the full mutated file for the invariant witness.

## Invariants

- [globalDrift] Changing the principles fingerprint invalidates each checked scope that uses it.
- [restored] Restoring all selected fingerprints restores clean status.
- [cycleSafety] A pending, unfinished dependency signals a cycle. Only unseen dependencies are entered.
- [coverageSafety] A frozen exemption never waives invariant sources or ordinary tests. The same single marker cannot cover both roles.
- [mutationSafety] Count a failed postcondition only when the failure and related location identify the target or a named invariant.
- [reviewSafety] Flag every removed rule and every retained invariant whose text or invariant status changes.
