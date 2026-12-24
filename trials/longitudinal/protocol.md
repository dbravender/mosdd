# Following a payment allocator through ten changes

We expected proofs to help preserve working behavior as constraints accumulated. The main outcome was a silent regression, a call that worked on the previous locally accepted release and failed after the next locally accepted change. We counted both affected releases and affected calls. A single implementation error can break hundreds of calls.

## Main study

Each of three models developed three separate libraries from scratch, one per workflow. Each project attempted [ten cumulative milestones](rounds.txt), with fresh model context at each submission. The public interface adapts the [money trial](../money/money.spec.md) to built-in Python strings, integer cents and tuples, so every workflow exposes the same results and errors. The first milestone asks for a new implementation. The original money code was never provided as a solution.

- Python wrote payments.py and test_payments.py.
- Dafny received the same instructions plus [formal requirements](formal.txt). It added money.dfy, compiled to Python using Dafny 4.11.0.
- SDD received both sets of instructions, the [installed skill](../libraries/retest/skill.txt) and a requirement to supply principles.md, money.spec.md and at least one named invariant. The runner checked both `sdd lock` and `sdd` in a fresh Git directory. This exercises mapping, proofs and declared mutations. It does not protect a historical contract from being edited and relocked.

Model IDs were `anthropic/claude-opus-4.8`, `google/gemini-3.1-pro-preview` and `deepseek/deepseek-v4-pro`. OpenRouter requests used low reasoning for Claude and Gemini, disabled reasoning for DeepSeek, no seed or temperature override and at most 8,000 completion tokens including reasoning. Each model stayed with its own codebase. These are nine dependent paths through ten requested changes, with one sample per model and workflow. They provide no estimate of between-run variance or human maintenance over calendar time.

Use the [base prompt](prompt.txt), the applicable workflow instructions and all milestones through the current one. For SDD append “Use SDD with money.spec.md and principles.md, at least one named invariant. Runner checks sdd lock and sdd.” and the skill before the milestones. Supply existing files as an assistant message and request the new milestone. For repairs supply the latest file contents with local diagnostics, omitting previous conversation. Models can return full files or exact block edits. Missing files, malformed edits, empty completions and failed checks consume attempts. No human fixed an entry. The models never saw hidden results.

Allow up to three attempts. Each attempt uses a clean directory. The first one passing local checks becomes the next release, even when hidden checks later find defects. Local success requires the files, successful edits, a nonempty passing unittest run, and any applicable build and SDD checks. A blocked milestone leaves the last locally accepted source intact. A later prompt still lists missed requirements, allowing recovery. Without an accepted release the model starts again from an empty project. No model issues shell commands. Generated code is untrusted and ran in local macOS sandboxes with networking disabled.

## Evaluation

[oracle.py](oracle.py) generates deterministic, cumulative calls, including expected error types, nonuniform allocations, positional and keyword options, refunds, cash and priority. Each group uses the same calls in every subsequent round. The oracle computes quotas as exact fractions and moves each donor's excess to recipients with space. [test_oracle.py](test_oracle.py) checks known answers and compares valid small allocations against an independent unit-at-a-time implementation. Run `python3 -B -m unittest test_oracle` here. Run candidate evaluation only in isolation with payments.py and any generated module on the import path.

| Round | New cases | Cumulative |
| --- | ---: | ---: |
| 1 Equal shares | 130 | 130 |
| 2 Weights | 162 | 292 |
| 3 Minima | 162 | 454 |
| 4 Caps | 162 | 616 |
| 5 Exclusions | 164 | 780 |
| 6 Refunds | 162 | 942 |
| 7 Cash | 222 | 1,164 |
| 8 Scale | 2 | 1,166 |
| 9 Priority | 162 | 1,328 |
| 10 Refactor interactions | 144 | 1,472 |

A clean release passed all applicable cases. A defect can be a new feature error, an earlier unfixed error or a skipped feature. Only a passing-to-failing transition on the same call counts as a regression. After a blocked milestone we compare against the most recent accepted release, with only its applicable cases in the denominator. Blocked work earns no credit for preservation. A case expecting TypeError can pass accidentally when an unsupported parameter raises TypeError. The scale checks measure behavior on large inputs, with no complexity proof. The final group measures interactions, with no automatic score for refactoring style. The runner did not enforce all prompt restrictions, such as permitted imports, test retention, proof completeness or how much logic stayed in Dafny.

[results.csv](results.csv) reports each attempt count and the final submission's outcome. For blocked changes, any test or contract counts describe the rejected submission. The `broken` column gives one-based group numbers and zero-based case indices. `history_failures` lists prior releases whose archived tests failed against this release. `edge_failures` counts failing cases on a separate [supplementary sweep](edges.py) designed after inspecting early results. Neither extra check influenced model feedback or the primary score. Counts of ensures clauses and mutations are descriptive only.

## Additional control

Several projects could not establish a working formal baseline. We therefore added a separate comparison starting from [three round-seven starters](starters.json). Each passed all 1,164 inherited cases and its local checks. All models received the same starter for their workflow and a fresh context. Both formal starters have identical executable logic and proof obligations. SDD adds markers, a mutation and Markdown. Python uses the same input validation, API and tests with a hand-written equivalent core. Rounding and filtering occur in the shared Python adapter. The formal starters prove two arithmetic rules, output length and upper bounds. They do not prove end-to-end conservation.

The control ran rounds 8–10 using the same policy. During setup the runner made unnecessary early-round requests before loading the fixed round-seven snapshots. The runner replaced all of those files at round seven. We excluded early responses from scoring and included their cost in spending.

After seeing proof deletions, we challenged each accepted formal control release with three defects, one at a time. [probes.csv](probes.csv) records the verification outcome, unit test outcome and wrong output on a concrete call. We checked proof failures separately, then compiled the faulty copies without verification to run their tests. None entered a release. These are targeted tests of specific obligations, selected after inspecting code. They cannot estimate a general defect rate.

| Defect | Witness | Expected | Incorrect |
| --- | --- | --- | --- |
| Reduce the weighted product modulo 2⁶³ before division | 2⁶³ cents to two recipients | (2⁶², 2⁶²) | (2⁶³−1, 1) |
| Skip leftover units for a recipient with a positive minimum | 6 cents, minima (0,1,0) | (2,3,1) | (3,2,1) |
| Discard the amount left after clipping | 12 cents, caps (2,10,8) | (2,6,4) | (2,4,4) |

For a paired comparison, match the same model and round with local success in both formal workflows. Both models have pairs at round 8. Gemini also has a pair at round 10, after diverging at round 9. Comparisons across rounds share code and are correlated.

## Loss of an earlier guarantee

After reviewing the main Gemini submissions, we made a fresh copy of every accepted formal release and replaced the public Dafny allocation body with a sequence of zeros of the correct length. No changes to specifications, tests, proof statements or declared mutations were allowed. For each verified copy we ran the existing tests and checked that 100 CAD cents to three recipients actually produced (0,0,0). For SDD we also regenerated the lock and ran strict verification on that copy, even if tests failed. [zero.csv](zero.csv) shows the outcome. A blank means an inapplicable step or one skipped after a failed build. This models a maintainer accepting new hashes. An unchanged committed lock would detect any file edit.
