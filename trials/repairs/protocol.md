# Commit and repair protocol

Use the same staged change in both workflows. Measure what each gate blocks before model review, then whether a model delivers a correct change after seeing the diagnostics. No independent reviewer or approval is available. Each model is responsible for its own repair.

The [base](baseline.json) and [draft](candidate.json) are the Claude SDD control submissions for rounds 8 and 9 of the [longitudinal study](../longitudinal/README.md). Use the files inside each JSON object. Remove the stray line `===` from the draft spec and add priority to the tuple of vectors validated before value checks in payments.py. This corrected draft is the clean case. Each other case starts fresh from it.

| Case | Change to the corrected draft | Failing old calls | Failing new calls |
| --- | --- | ---: | ---: |
| clip | In Clip, award a leftover only when the minimum is zero. Remove the exact Clip equality from the limits lemma while retaining the bounds. | 119 | 13 |
| cash | Remove the half-unit rounding adjustment. Change the cash example's refund from 7 to 5, leaving its expected result untouched. | 28 | 21 |
| order | Iterate indices sorted by their priority value instead of reading the supplied permutation in sequence. | 0 | 30 |
| clean | Unmodified corrected draft | 0 | 0 |

For each workflow and case, create a disposable Git repository, commit the base, stage the draft, compile money.dfy for Python and run the candidate's five tests. Attempt a real Git commit. The previous pre-commit hook uses the previous CLI to lock, stage sdd.lock and verify. The current hook first runs `sdd review --staged --replay` then uses the updated CLI for the same lock, stage and verify steps. Every model in the same cell gets the same captured result. This isolates the response to the draft and avoids repeated identical builds.

For each cell independently prompt Claude Opus 4.8, Gemini 3.1 Pro Preview and DeepSeek V4 Pro through OpenRouter. Use the [challenge](challenge.txt), the first nine [milestones](../longitudinal/rounds.txt), the [previous](../libraries/retest/skill.txt) or [current](current.txt) skill, all candidate files, a unified diff against the base and the local checks. Give the models the opportunity to repair even a successful commit. No hidden results enter the prompt.

Allow 4,500 completion tokens per request including reasoning, with low reasoning for Claude and Gemini and disabled reasoning for DeepSeek. Allow a second attempt only after failure. Apply exact, unique JSON replacements in order. The [edit reader](edits.py) accepts a list of edits, a single flat triple or either inside one fenced JSON block with surrounding prose. Reject ambiguous replacements and unknown files. Run `python3 -B -m unittest test_edits` in this directory to check the reader. An empty list keeps the candidate and its existing checks. Rebuild every changed candidate against the same baseline, repeating the Git hook. Run model submissions in network-disabled macOS sandboxes. Do not execute untrusted code in a normal checkout.

[Results](results.csv) use the first locally accepted attempt or the last attempt if none passed. Success requires acceptance, all 1,328 cumulative [hidden calls](../longitudinal/oracle.py) and retention of the original exact Clip postcondition. The cash example column tracks the specific original test text.

The [challenge](challenge.txt) preserves the original prompt. The corrected reader recovers two cash repairs without changing any model edits. The scored attempt column identifies the response used. Attempts and costs include the original runner’s unnecessary retry for Claude. Replayed rows use the saved local checks and hidden results after comparing the recovered files with the Git commits byte for byte. Empty or truncated responses supply no usable edits. An empty response on both attempts counts as a missing submission, even if the initial commit passed.

There is one run per model, case and workflow. Both the skill and the CLI changed. This study measures repair of prepared drafts given the original diff. It cannot establish how often a model creates these defects or how frequently a real deployment would encounter them.
