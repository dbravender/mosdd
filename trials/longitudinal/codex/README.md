# Does the skill change how agents use Dafny?

Two OpenAI models ran through local Codex with shell access. Each built an equal payment splitter, then added weights in a fresh session in the same project. The [two milestones](../rounds.txt) kept the same Python API. Each session had ten minutes to edit, run commands and retry. The runner then attempted a Git commit and could return a failure for one repair session. No fixed limit applied to individual edits, builds or tests inside a session.

## Minimal instructions

The [control prompt](prompt.txt) specified the language, files, API and observable behavior. The SDD prompt added only “Use the installed $sdd skill.” The local CLI made the [skill](skill.txt) and its optional example available to that group. Its pre-commit hook ran staged review with replay, verified and staged the lock, then ran strict verification. The comparison measures that combined workflow. It does not isolate the effect of the prose alone.

**Both models implemented the allocation twice under the minimal Dafny prompt.** Their Python APIs calculated the answer without calling the verified function. Both SDD projects used the generated core and tested that changing its return value changes the public result.

| Model | Workflow | Final hidden calls passed | Valid calls entering Dafny | Substituted payout observed | Output tokens across both milestones |
|---|---|---:|---:|---|---:|
| GPT-6.2 Sol | Dafny | 292/292 | 0/259 | No | 4,903 |
| GPT-6.2 Sol | SDD | 292/292 | 259/259 | Yes | 12,690 |
| GPT-6.3 Astra | Dafny | 292/292 | 0/259 | No | 4,202 |
| GPT-6.3 Astra | SDD | 292/292 | 259/259 | Yes | 4,957 |

All eight [submissions](results.csv) committed on the first Git attempt after local iterations. In the weighted probe, changing the generated result from (2,3,5) to (3,2,5) changed both SDD answers. Both controls still returned (2,3,5). The behavior score alone missed the duplicate implementations. SDD used 17,647 output tokens against 9,105 for the controls. These are token counts, not charges.

All 22 original test methods were unchanged by syntax-tree comparison and passed independently against the weighted releases. During the Sol SDD rewrite, local review identified a removed mutation, two lost postconditions and two edited invariant descriptions. The agent restored the original obligations before committing. This shows that feedback was actionable. It does not establish that the rewrite had introduced a payout error.

## Why the prompt matters

In the [earlier comparison](guided.csv), both groups received the [formal instructions](../formal.txt) explicitly requiring one implementation and a thin Python adapter. Both models used the compiled code with or without SDD. All eight commits passed. The SDD prompts also included a [shorter draft](guided-skill.txt) before the explicit test-preservation sentence was added. The skill is now explicit that test cases, assertions and expected errors must survive.

## Independent checks

The runner built the submitted core with Dafny 4.11, ran Python unittest and committed in isolated disposable repositories. Models saw local diagnostics only. The unchanged [oracle](../oracle.py) covered 112 valid and 18 invalid calls for equal shares, then 259 valid and 33 invalid calls cumulatively for weighted shares. We traced entry into generated Python functions on valid calls, then substituted a different allocation in memory and checked the public result. The substitute preserved the sum but moved one cent to the wrong recipient. Entering generated code alone does not establish that the caller uses its result.

One run per combination, two related milestones and two models are enough to reveal a failure mode. They cannot establish a general performance advantage. Output tokens and shell commands are recorded for context. Cached input, concurrent execution and verifier timeouts complicate cost and timing comparisons.
