# Middleout Spec Driven Development (MOSDD)

Source: generated/sdd.rs
Source: sdd.dfy
Depends: lock.spec.md
Depends: merge.spec.md
Depends: review.spec.md
Depends: dependencies.spec.md
Source: src/main.rs
Source: src/setup.md
Source: src/cache.rs
Source: src/init.rs
Source: src/review.rs
Source: src/caller.rs
Source: src/mutation.rs
Source: src/tree.rs
Source: Cargo.toml
Source: Cargo.lock
Source: examples/repo.rs
Source: ../.gitattributes
Source: ../prek.toml
Source: ../.github/workflows/verify.yml
Source: ../README.md
Source: ../SKILL.md
Test: tests/lifecycle.rs
Test: src/tests.rs
Test: tests/mutations.rs
Test: tests/commit.rs

## Intent

Help reviewers compare formal contracts with human intent, see which behavior is proved or tested, and identify changes since the last review. The skill guides that review and the CLI checks drift, source and test links and proofs.

## Interface

- [tooling] Keep project tooling Rust-only. Reject new executable scripts and non-Rust tooling source in the repository check. Allow the GitHub Actions configuration at .github/workflows/verify.yml. Preserve the example and proof exceptions in principles.md.
- [binding] Cargo builds the CLI from tracked generated/sdd.rs without running Dafny. The repository generate task verifies and translates sdd.dfy, merge.dfy, lock.dfy, review.dfy and dependencies.dfy with Dafny 4.11.0 and determinism enforced. Repository check, lock, core and pre-commit independently regenerate in a temporary directory and reject any byte difference without rewriting the checkout. Substituting an always-clean result must hide drift from the CLI and fail the existing drift test.
- [local] Implement the CLI entirely in Rust. Invoke Python only for Python examples. Check file snapshots, source and test links and proofs offline. Project tests run separately.
- [check] `mosdd` checks the working directory against its mosdd.lock. Report each changed path once in sorted order. Exit 0 on success, 1 for verification errors. Write progress to stdout and diagnostics to stderr.
- [setup] `mosdd --setup` prints the embedded skill with a working example without touching project files. Keep the example out of the default skill. Point new projects to it and give actionable fixes for missing markers, missing lemma results and invalid mutations.
- [checkpoints] The shared skill follows plain-language review instructions from the user or principles.md. Both starters leave review preferences to the user and create no separate approval configuration or local skill copy.
- [init] In an empty directory or empty Git root, `mosdd init --target rust` or `mosdd init --target python` creates the chosen Dafny project from the setup example, installs a read-only pre-commit hook, tests the compiled binding and records the first lock. Never replace existing files or hooks. Run `mosdd pre-commit` to require the staged bytes including the lock to match the worktree. Verify that snapshot before rebuilding bindings for archived and current tests without repeating proof work.
- [target] Require an explicit choice of Rust or the Python example. Prompt only in an interactive terminal. Missing or unsupported targets exit 2 without modifying files. Record the selection in mosdd.target, check it in every scope and cache key, and build Rust with determinism enforced. Use the Python target when mosdd.target is absent. Rust projects must work without a Python interpreter.
- [caller] `mosdd test` builds the sibling Dafny core outside the checkout and runs declared current Cargo tests or example unittest suites. Reject missing, empty or failing suites. Before skipping verification in pre-commit, require the caller core in the verified lock. The starter must test substitution through the public API.
- [dev] `mosdd --dev [SUBTREE]` warns on a missing initial lock or initial drift, including unstaged deletions, and continues verification without updating the lock. All other checks remain strict.
- [scope] `mosdd SUBTREE` checks a directory inside the project against the same lock. Select specs below it, their transitive Depends: specs and their verification inputs. Ignore unrelated files even inside the selected directory. Select the same specs even when Git treats pathspecs literally. Require a nonempty selection of specs. If discovery fails, report drift within the requested directory alongside the discovery error.
- [tree] `mosdd lock` atomically records only discovered specs, their Source: and Test: files, transitive Depends: inputs, sibling invariant proofs, applicable principles.md and configured mosdd.target after verification. Require explicit declarations for other inputs. Never infer imports. After `# mosdd tree v1`, write one Git blob ID, two spaces and the relative path per line, sorted by path.
- [help] `help`, `--help` and `-h` print usage.
- [usage] Invalid command syntax exits 2 with guidance.

## Maintenance

- [preserve] Before replacing the lock, compare the working tree with HEAD. Also support an explicit baseline and staged review. Flag deleted rules, changed or demoted invariants, removed Rust or Python test names, lost mutations, and changed Dafny guarantees or additional preconditions on existing declarations. Fail closed on unreadable snapshots.
- [review] For flagged losses require a rationale and approval with an explanation from a separately configured reviewer. Provide the previous and candidate changes as data. Run a configured reviewer for other changes as well. Support requiring it for all changes. Never choose a reviewer from project files.
- [replay] On explicit replay run archived Rust and Python test suites against the candidate in temporary directories, compiling the applicable Dafny core for the selected language. A failing, missing or empty suite blocks approval. Do not run project tests during ordinary lock or verification. When a project with no specs, mosdd.target or Dafny source first declares a target and spec, preserve review of removed tests and leave the original native suites to the project runner. Preserve native unittest discovery and replay outside that transition.
- [workflow] Run staged review and replay from the repository pre-commit hook. Have prek invoke the Rust runner directly through Cargo without requiring Make or a Makefile. For missing evaluations identify the affected guarantees, say MOSDD EVALUATION REQUIRED and print the command to inspect the request. The prompt alone cannot approve a change. Keep ordinary strict verification offline and read-only. On main pushes and pull requests, run the core and extended checks through prek. Compare the staged snapshot with the previous main commit or pull request base, including whitespace checks and archived replay.

## Verification

- [format] Require canonical lock rows with unique relative paths and consistent lowercase Git object IDs. Reject malformed locks even in development mode.
- [verify] Assume stable inputs during verification. Reject differences between the initial and final snapshots. Every selected input must be tracked or nonignored, present and distinct from mosdd.lock. Unrelated file changes must leave the lock unchanged.
- [paths] Use regular project files reached through directories inside the project. Reject symbolic links along the path.
- [stableLock] Allow one writer at a time. Before success or replacement, require the original lock contents or continued absence.
- [order] Visit dependencies once before dependents. Require relative paths for Source, Test and Depends and resolve them from their spec. Require Source or Depends and reject cycles.
- [principles] Require the nearest principles.md within the project and Git boundary to contain text.
- [mapping] Require a standalone `@spec:id` in a declared Source for each rule and invariant, independently of test and proof links. Use dedicated marker lines beginning with //, # or -- followed by space-separated markers. Ignore inline tokens and assignments. In Python require actual comments, excluding multiline string contents. A shared Source and Test file needs two distinct marker lines for an ordinary rule. Reject ambiguous marker ownership across selected specs. The nearest principles.md may list frozen ordinary IDs as `Frozen: project/relative.spec.md id ...`. Only those exact source links are exempt.
- [coverage] Read indented rules and headings, including tabs. Require unique, nonempty `- [id] rule` entries and a standalone `@spec:id` in declared Test files for each ordinary rule. Among selected specs sharing a Test file, each ordinary rule ID must be unique.
- [invariants] Under `## Invariants`, require a passing Dafny correctness result named exactly after each ID in sibling NAME.dfy. Require a top-level lemma with an explicit postcondition beyond literal true, numeric constants or direct reflexive comparisons. Review semantic adequacy separately. Require the exact sibling even if another file proves the same claim.
- [compile] On a cache miss compile each selected .dfy file for its selected target once in an isolated temporary directory. Compile declared Dafny inputs and sibling invariant proofs. Skip undeclared standalone files. Leave no generated files in the checkout on success or failure.
- [mutation] For each Dafny file proving invariants, require one or more standalone // @mutate Name = expression lines. Independently replace only the body of that executable top-level function or predicate in a temporary copy. Each mutation must break a postcondition of the target or a named invariant. Reject survivors, invalid replacements, timeouts and unrelated failures.
- [proofs] On a cache miss verify each selected Dafny file once during compilation, reject include directives and require an empty Dafny audit report. Accept generic lemmas and reject assumptions, unproved claims and stale external dependencies.

- [reuse] Reuse only successful self-contained Dafny proof checks for identical source, invariant IDs, verifier binary, toolchain and settings. Cache outside the checkout. Keep snapshot, mapping, maintenance review and test checks independent. Recheck on cache failure or MOSDD_NO_CACHE=1.
- [feedback] Accept opaque mutation targets. Check independent mutations with bounded parallelism and report errors in source order with file, directive line, outcome and retry guidance. A direct target postcondition failure suffices. Otherwise check the full mutated file for the invariant witness.

## Invariants

- [globalDrift] Changing the principles fingerprint invalidates each checked scope that uses it.
- [restored] Restoring all selected fingerprints restores clean status.
- [cycleSafety] A pending, unfinished dependency signals a cycle. Only unseen dependencies are entered.
- [coverageSafety] A frozen exemption never waives invariant sources or ordinary tests. The same single marker cannot cover both roles.
- [mutationSafety] Count a failed postcondition only when the failure and related location identify the target or a named invariant.
- [reviewSafety] Flag every removed rule and every retained invariant whose text or invariant status changes.
