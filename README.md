# Middleout Spec Driven Development (MOSDD)

Write the business rule in Markdown, prove it in Dafny and test the generated code through the application’s public API. The [skill](SKILL.md) guides the agent. The [CLI](cli/) checks the proofs, tracks declared inputs and flags changes that may weaken guarantees.

## Get started

Install Git, Rust with Cargo and Dafny 4.11.0. Run these commands from the repository root.

```sh
cargo install --locked --path cli
mosdd --setup
```

In an empty directory, run `mosdd init --target python` or `mosdd init --target rust`. The Python starter requires Python 3.10+. The Rust starter uses Cargo offline. If runtime crates are missing, populate the cache in a trusted scratch project with `dafny build -t:rs --enforce-determinism -o verified_core price.dfy` and `cargo test`.

Initialization creates a working example, tests the binding, writes `mosdd.target` and `mosdd.lock`, and installs a local Git hook. Tell the agent when to pause in conversation or in `principles.md`. For example, “Show me the proposed business rules before writing code.”

## Change a rule

1. Describe the intended behavior and edge cases in `NAME.spec.md`. Give each rule a stable ID. Declare `Source:`, `Test:` and `Depends:` paths relative to the spec. Include build inputs explicitly.
2. Put a dedicated `@spec:id` comment beside each implementation. Add a separate marker in a declared test for each ordinary rule.
3. For each invariant, write a top-level lemma with the same ID and an explicit postcondition in `NAME.dfy`. Include at least one mutation per proof file. Choose a plausible wrong implementation that the proof must reject.
4. Run the checks, review the diff and commit the lock with the change.

```sh
mosdd --dev   # Check work in progress and report drift
mosdd test    # Build the generated code and run caller tests
mosdd lock    # Review changes, verify and record declared inputs
mosdd         # Verify the project against the lock
```

For example, the price must equal the number of complete pairs. Returning zero satisfies an upper bound alone. The lower bound rules it out.

```dafny
// @spec:pairs
// @mutate Price = 0
function Price(n: nat): nat { n / 2 }

lemma pairs(n: nat)
  ensures 2 * Price(n) <= n < 2 * Price(n) + 2
{}
```

Dafny proves the stated properties for the allowed inputs. Review the assumptions and test the actual caller. See the [payment example](trials/money/payments.py) and [trial results](trials/README.md).

## Review and CI

Run project code only in a trusted checkout or isolated environment. Temporary directories provide no sandbox. Keep inputs stable during verification.

- `mosdd pre-commit` checks the staged snapshot, verifies proofs and runs baseline and current tests. Install it in each clone and repeat the checks in CI.
- `mosdd review --base REV --replay` runs the baseline’s declared tests against the candidate. Use a trusted local commit. Run current tests separately.
- `mosdd review --staged --prompt` shows the review request. MOSDD flags changes such as dropped tests, weakened postconditions and new preconditions. These checks are syntactic and can miss semantic changes.
- Restore lost guarantees or explain the change in `MOSDD_CHANGE_REASON`. Set `MOSDD_REVIEWER` to an absolute path outside the checkout. The reviewer receives the rationale, findings and diff on stdin. Approval requires exit zero, `APPROVE` alone on the first line and an explanation below. Protect the reviewer and baseline in CI. Use an offline reviewer for private code.
- Use `--require-review` with `mosdd review` to require independent review even for unflagged changes. Use `MOSDD_NO_CACHE=1 mosdd` to verify without cached proof results.

## This repository

Run `prek install` once per clone. The hook calls Cargo directly for staged review, test replay, LF and formatting checks, strict Clippy, full verification and Rust tests. Stage all intended files, including the updated lock. Untracked nonignored files block the hook.

```sh
cargo run --quiet --frozen --manifest-path cli/Cargo.toml --example repo -- check
```

Replace `check` with `lock` to update the lock, `core` for the core checks, `test-money` for the payment example or `test` for the extended suite. The [repository runner](cli/examples/repo.rs) and [CLI tests](cli/tests/) define the checks. See the [spec](cli/sdd.spec.md) and the compiled Dafny implementations for [lock validation](cli/lock.dfy), [sorted comparison](cli/merge.dfy), [dependencies](cli/dependencies.dfy), [contract review](cli/review.dfy) and [verification decisions](cli/sdd.dfy). Rust supplies file contents, parsed declarations, ordered keys and traversal state.
