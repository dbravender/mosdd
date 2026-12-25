# Does requiring a bad implementation help?

The revised SDD workflow caught more obvious proof gaps on new libraries. It took more attempts and showed no delivery advantage. On maintenance, the two formal workflows tied on delivery, defect detection and proof challenges across the shared successes.

| Workflow | New libraries | Changes | Requests across both | Reported cost |
| --- | ---: | ---: | ---: | ---: |
| Python | 7/9 | 6/9 | 30 | $0.74 |
| Dafny + Python | 6/9 | 7/9 | 41 | $1.78 |
| SDD + Dafny + Python | 5/9 | 7/9 | 51 | $2.94 |

The 54 runs cost $5.47 before rounding individual rows. Delivery required all local checks plus all applicable hidden cases. In the fresh Claude overlap project, all 2,841 cases and the author's tests passed. The mutation used a body-local variable that disappeared when replacing the body. SDD correctly refused the evidence. Counting behavior alone gives 6/9 fresh successes for each formal workflow.

## Compare the same model on the same task

These comparisons include only pairs where both formal workflows delivered. The tests faced six independently supplied API defects per task. The proof challenges changed only the executable core and kept its contract. A verification failure counts only for a failed proof obligation.

| Challenge | Dafny | SDD |
| --- | ---: | ---: |
| New, tests detected API defects | 24/30 | 20/30 |
| New, proofs rejected a grossly wrong body | 0/5 | 3/5 |
| New, proofs rejected a single wrong output | 0/5 | 1/5 |
| Changes, tests detected API defects | 29/36 | 29/36 |
| Changes, proofs rejected ignoring the feature | 3/6 | 3/6 |

Gemini's first rate limiter allowed a body that always returned `(true, 0, 0)`. Its overlap contract allowed zero for every input. The CLI reported both survivors and Gemini strengthened the contracts. Some broad challenges overlap with the models' own mutations. The narrower challenges show how much room for error remained.

For example, both SDD calendars rejected their declared mutations. Both still verified and passed their own tests when we changed only `shift(1, -4)` from Wednesday (−5) to Friday (−3). Both days are weekdays before the start. A contract must also count the working days traversed to distinguish them. Claude's SDD calendar even omitted the requested direction property. Delivery measures executable behavior and automated gates, with no manual score for completeness of the prose or proofs.

In maintenance, SDD won Claude's holiday calendar pair when the plain Dafny response hit the token limit and left the old API. SDD lost DeepSeek's cleanup pair when it rejected a combined duration above one day. All 2,841 old cases passed and 1,152 of 2,900 new cases failed. The starter's existing mutation could satisfy the file requirement without testing the new behavior.

## Reproduction and limits

Use the [original protocol](../protocol.md), [tasks](../tasks.json), [base checks](../check.py) and [base defects](../mutations.py). We reran every arm with up to ten workers per cohort. The [archived skill](original-skill.txt) (execution warning edited for Dafny) was replaced with the [shorter skill](skill.txt) (SHA-256 `dee390aff017ecea53c2f767923ab8f2d6a4ef6cee3d9b757ee470b4c808c1e5`). SDD required at least one rejected mutation per invariant-bearing file. After hardening the CLI against undefined expressions we replayed lock and strict verification on all 13 locally successful SDD projects. All passed.

For maintenance, [nine starters](seeds.json) drawn from earlier Gemini solutions passed the original checks. The two formal arms started with identical executable logic, proofs and tests after stripping marker lines. Python used the same tests. Replace “No existing files or project policy.” with “A working project is supplied.” Append the following and the task's [change](changes.json). Supply the starter files as a prior assistant response, then ask for changed files in full.

> MAINTENANCE TASK. The previous description is the existing behavior. Preserve it for default arguments. Update the existing project and tests. Do not change the public name. The new parameter is positional or keyword. Provide a meaningful property of the change if using verification.

Run [change checks](change.py) alongside the old cases and [faults](faults.py) against each test suite with the parent study directory on PYTHONPATH. These cover 16,434 holiday, 2,900 cleanup and 11,422 reserve calls. Hidden results never entered model feedback. Run untrusted submissions in isolation.

In [results.csv](results.csv), `proof_probe` replaces calendar logic with a fixed Monday offset by direction for nonzero counts, overlap with zero and admission with denial and zero state. The multi-output method used a multiple return after correcting an invalid tuple assignment in the probe. `targeted_probe` changes just the calendar case above, drops a minute from `overlap(1439,2,0,1)` or drops carry from `admit(3,5,0,0,2,1)`. For maintenance it instead freezes the new feature input at its default inside the core. A probe marked `survived` passed verification and failed tests. `survived-both` passed both. Empty cells indicate unavailable or inapplicable checks. Invalid mutation scores indicate tests that failed on the reference.

Each model tried each task once per workflow. The [previous run](../README.md) used different samples. The skill, CLI gate and feedback changed together. These results cannot isolate the effect of shortening the prompt or establish a general model ranking.
