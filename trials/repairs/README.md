# Can models repair a blocked payment change?

The new pre-commit hook stopped both prepared regressions before model review. The previous workflow accepted both. Models fixed **5 of 6 blocked submissions**. DeepSeek’s clipping repair failed the tests. The table also includes reviews of drafts that passed the hook.

| Prepared draft | Previous gate | Current gate | Previous successful responses | Current successful responses |
| --- | --- | --- | ---: | ---: |
| Lost clipping proof and wrong leftovers | Passed | Blocked | 3/3 | 2/3 |
| Rounded cash down and weakened an example | Passed | Blocked | 3/3 | 3/3 |
| Misread the new priority permutation | Passed | Passed | 1/3 | 1/3 |
| Correct change | Passed | Passed | 3/3 | 1/3 |
| Total | | | 10/12 | 7/12 |

The gates ran once per distinct draft and workflow. The models independently reviewed the same diff, including drafts that passed. A successful response required a valid submission, passing local checks, retained exact clipping postcondition and all 1,328 hidden calls. The original runner incorrectly rejected two working cash repairs because of JSON formatting. Replaying Claude’s single edit and DeepSeek’s fenced edits produced files identical to the verified commits. This corrects the current score from 5/12 to 7/12. The previous score stayed at 10/12.

If models intervene only when blocked, the current workflow would yield 8 correct commits, 3 incorrect commits and 1 blocked change. The previous workflow would yield 3 correct and 9 incorrect commits. This calculation counts each of four drafts once per model and keeps every initially accepted draft. It reuses the same observations.

The correct draft passed both gates. Under the current workflow Claude returned empty responses and DeepSeek changed working rounding code, failing tests. These count as unsuccessful model responses even though the initial good commit remained available. In both workflows only Gemini fixed the new priority bug. The existing tests used permutations equal to their own inverse, so they could not distinguish the two interpretations. A three-cycle such as (1,2,0) exposes the difference.

Keep the check for lost guarantees and replay prior tests. Require a new example that distinguishes the intended feature from a plausible misunderstanding. The evidence here supports automatic detection of these particular regressions. It does not establish a general effect on model ability. The sample is small, both the skill and CLI changed, and the close-up diff made the regressions visible in both workflows.

The [24 evaluations](results.csv) used 31 OpenRouter requests costing $1.5621 in total. The previous workflow used 13 requests costing $0.6786 and the current workflow used 18 costing $0.8835. Local pilot and formatting replays required no paid requests. See the [protocol](protocol.md) for the inputs and scoring.
