# Payment maintenance with a Git hook

**Prediction.** Reviewing the staged change and replaying prior tests should prevent some previously working calls from breaking. The same checks can prevent otherwise working changes from shipping. Measure both.

## Cohorts

Repeat the [earlier study](../protocol.md) with the same [prompt](../prompt.txt), [formal instructions](../formal.txt), [milestones](../rounds.txt), model IDs, 8,000-token completion budget and three submissions per milestone. All nine projects start from empty Git histories with an empty baseline commit. Each attempt gets a clean checkout carrying the Git history of the last accepted release. After a blocked milestone, discard uncommitted changes and ask for all cumulative requirements at the next milestone. The separate control starts with the [round-seven snapshots](../starters.json), verifies all 1,164 inherited calls and attempts only rounds eight through ten.

Use the [original skill](original.txt) throughout both cohorts. The SDD prompt adds the following before the skill.

> Use SDD with money.spec.md and principles.md, at least one named invariant. Git pre-commit runs sdd review --staged --replay, sdd lock and sdd. If blocked restore guarantees yourself and resubmit. No reviewer available.

Check the files and edits, build the formal core if applicable and run the candidate's Python tests before attempting a commit. Require a nonempty test run. All three workflows use Git. Only SDD uses this pre-commit hook, installed in each disposable repository before the first model commit.

```sh
#!/bin/sh
set -e
echo "SDD pre-commit"
sdd review --staged --replay
sdd lock
git add sdd.lock
sdd
```

Model code runs under macOS sandbox profiles without network access. A failed submission returns the latest candidate files and the first 4,500 characters of each failed check to the same model if an attempt remains. Passing local checks ends the milestone. The model never sees the hidden calls or their outcomes. A final-attempt block has no fourth submission. No model runs shell commands.

## Scoring

Use the unchanged [oracle](../oracle.py). A clean milestone needs a successful commit and zero failures across all groups so far. A regression means a call that passed on the previous accepted release now fails. A previously missed feature remains a defect until fixed. Count first releases separately from transitions. A blocked milestone contributes no new transition. The control's starter counts as a previous release.

Score hook rejections offline as a separate observation. A candidate can pass every hidden call and still have inadequate proof evidence. A hook rejection is evidence of a prevented behavioral regression only when the candidate broke a previously passing call. Count rejected attempts separately from affected milestones and check the saved retry prompts for the actual diagnostics.

The [oracle tests](../test_oracle.py) compare 1,123 small valid cases with a unit-at-a-time calculation. A separate local audit checked the other 74 payouts using integer division, clipping and a single pass over spare capacity. It also checked the 96 type errors and 179 value errors using a separate input classifier. All agreed. These checks share the written requirements and cannot establish completeness.

## Setup trials

Repeat just the first SDD milestone once per model with the [expanded example](first.txt), then again with the [revised example](guided.txt) and corresponding CLI diagnostics. Preserve the longitudinal runs unchanged. The new examples illustrate price per pair, without supplying allocation code. The runner calls the hook on submission. Models receive the guide directly and cannot independently invoke the new development command.

The main runner tolerates Markdown fences. The control also strips standalone `===` separators. Both setup trials additionally preserve an empty replacement at the end of an edit. Count runner errors and empty completions separately from build and hook failures. These are small descriptive trials. Changes in the runner, instructions, diagnostics and model sampling preclude attributing the difference to any one change.

## Additional checks after observing the results

[Breakdown](breakdown.csv) separates expected tuples from expected exceptions. For each committed release, inherited failures also failed on the previous release. Regressions previously passed. New cases include every milestone since the last commit, including missed milestones. If there is no previous release, all cases are new. Each row replays earlier cases, so summing failures over releases would double count persistent issues. The original results use `clean` for all checks passing, `defect` for hidden failures without a regression, `regressed` for any newly broken old case and `blocked` for no commit. The last category includes attempts that never reached Git.

[Runtime traces](trace.csv) profile each valid call in the sandbox after importing the candidate. Count the first Python call whose code filename ends in `/module_.py`, then turn profiling off until the next allocation. A zero count is evidence the generated functions were bypassed. Entering a function does not prove its result was used or that it covered every business rule. The trace did not affect feedback or original acceptance.

[Attempts](attempts.csv) distinguishes missing completions, invalid files or edits, missing invariants, builds, tests, hook checks and accepted commits. The runner logged no independent review approval. The original model prompts included the skill on each SDD request but had no tool interface. The submission limit covers all edits, including mistakes in the runner's file format. A local replay stripped unambiguous separators and preserved trailing deletions. This was a diagnostic, with no substitution of files into later rounds.
