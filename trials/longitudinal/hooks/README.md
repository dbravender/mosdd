# Does pre-commit review preserve payment behavior?

The hook detected two attempts to drop guarantees in one maintenance change. Both drafts still passed all hidden calls. Across this sample we observed no hook rejection of a previously working payout that had started failing. The comparison cannot establish a reduction in regressions.

**The main study uncovered a disconnect between proofs and production.** All seven accepted SDD releases came from Gemini. Its [final code and spec](gemini-final.json) imported the generated module and implemented weighted splits, remainders and overflow in Python. [Tracing](trace.csv) found no call to a generated function across 6,128 valid inputs over these releases, counting repeated cases. Its Dafny proof covered equal shares. The main SDD results measure the Python behavior and the checks the project passed. They cannot establish that a verified core maintained those payouts.

## Main study from scratch

OpenRouter declined further requests after 83 of 90 completed milestones. Claude's SDD rounds 7–10 and Dafny rounds 8–10 are excluded. Only a commit after an earlier accepted release can regress. Cases accumulate over time, so one defect can affect multiple milestones.

| Workflow | Committed | All payouts correct | All exceptions correct | Changes regressing earlier calls |
|---|---:|---:|---:|---:|
| Python | 25/30 | 22/25 | 3/25 | 1/22 (256 payouts) |
| Dafny | 10/27 | 10/10 | 10/10 | 0/8 |
| SDD | 7/26 | 7/7 | 0/7 | 1/6 (one exception) |

The [original all-checks score](results.csv) counted 3/30 Python, 10/27 Dafny and 0/26 SDD. This includes setup and penalizes each inherited error on every release. The table separates functional outcomes. Neither measure certifies that the adapter used the verified implementation.

Of 67 SDD submissions in completed milestones, 16 were empty, 18 had file or edit errors, 16 failed compilation or verification, one lacked a declared invariant and one failed unit tests. The remaining 15 reached Git. [Eight hook rejections](hooks.csv) concerned first-release evidence. Six of those attempts passed all hidden calls at that point. Seven of eight rejections had an attempt left and the next prompt contained the diagnostic. Only Gemini's fourth milestone subsequently committed, with three invalid-input errors.

## Matched final releases

Gemini was the only model to commit round ten from scratch in all three workflows. These counts measure the same calls on each release.

| Workflow | Valid payouts correct | Invalid calls with expected exception | Valid calls entering generated Dafny |
|---|---:|---:|---:|
| Python | 1,197/1,197 | 268/275 | Inapplicable |
| Dafny | 1,197/1,197 | 275/275 | 1,197/1,197 |
| SDD | 1,197/1,197 | 267/275 | 0/1,197 |

All eight final SDD failures were already present in round nine. Round ten passed all 144 newly added calls. Seven invalid inputs paired negative cents with a wrongly typed option. The public API checked cents too early and returned ValueError instead of TypeError. For a three-entry maximums tuple and count two, it returned IndexError instead of ValueError. This last case had worked in round four and regressed in round five. [The brief](../rounds.txt#L1) specifies type precedence and vector length. The model's spec reduced the type rule to “Exact built-in types only.” Links alone could not detect the omission.

## Maintenance from a shared working starter

The [control](control.csv) began with the same API behavior and 1,164 passing calls per starter. Both formal starters used matching arithmetic. Each model attempted three changes. The SDD hook [blocked two attempts](control-hooks.csv) on Gemini's optimization. It identified two lost postconditions and a new precondition. Gemini got the first rejection in its third prompt, failed again and retained the earlier release. It later completed the next two milestones. All four accepted SDD changes called the generated core on every valid input.

| Workflow | Committed | All valid payouts correct | All exception types correct | Changes regressing earlier calls |
|---|---:|---:|---:|---:|
| Python | 7/9 | 6/7 | 7/7 | 1/7 (23 payouts) |
| Dafny | 7/9 | 6/7 | 6/7 | 0/7 |
| SDD | 4/9 | 4/4 | 4/4 | 0/4 |

The denominators matter. Fewer accepted changes mean fewer opportunities to regress. A missing feature can fail newly added cases without breaking any previously working call.

## Setup follow-up

One new run per model used the same first milestone and up to three submissions. The [original guide](original.txt) yielded 0/3 passing projects. The [expanded example](first.csv) yielded 1/3. With [the revised function contract and diagnostics](guided.csv), Claude passed on attempt one and Gemini on attempt three. Both passed 112 valid payouts and 18 invalid calls and invoked the generated function on all valid calls. DeepSeek exhausted its attempts on build errors. The main study stayed on its original guide. These small trials do not establish a lasting effect.

## How to read the experiment

The runner supplied the full skill in the context of every SDD request and ran the commands itself. The models could not run local checks between submissions. Empty completions and file editing errors consumed attempts. The [protocol](protocol.md) describes the Git hook, scoring and limitations. The [call breakdown](breakdown.csv) distinguishes inherited failures from regressions and misses on new calls. The [attempt log](attempts.csv) separates build failures from hook rejections.

A stronger maintenance test would start from a shared working project, vary only SDD enforcement and offer the same local tools and cost budget. Check that the boundary actually consumes the generated result. Report feature delivery, retained behavior, preserved guarantees and cost independently.


## Spending and coverage

The 259 billed requests cost $13.0244, including $10.6282 for the main study, $1.7878 for the starter control and $0.6084 for the setup trials. The attempt log covers 258 requests in completed milestones. One empty Claude SDD submission in round seven cost $0.211805 before the next request was declined. It is included in spending only. The OpenRouter key went from $26.0403 to $39.0647. The account balance of $0.68 was below the provider's reservation requirement even after outstanding calls settled. No more requests are scheduled.
