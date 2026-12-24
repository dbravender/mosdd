# Does SDD help models build better libraries?

The skill did not improve delivery over the same Dafny workflow without SDD in this run. It added machine-checked links from requirements to code, tests and proofs. The most common weakness was a contract that constrained the range of the answer while permitting an incorrect result.

We ran 27 independent projects. Each model implemented a business-day calendar, the overlap between daily shifts crossing midnight, and a token-bucket rate limiter. Each project had up to five turns with actual build and test diagnostics. Unlike the [earlier grid pilot](../grid/README.md), this comparison allowed repeated edits in response to local results.

## Delivery

| Workflow | First local pass | Final local pass | Also passed hidden checks | Requests | Cost |
| --- | ---: | ---: | ---: | ---: | ---: |
| Python | 6/9 | 9/9 | 6/9 | 12 | $0.37 |
| Dafny + Python | 4/9 | 6/9 | 6/9 | 23 | $0.88 |
| SDD + Dafny + Python | 3/9 | 4/9 | 4/9 | 30 | $2.54 |

Local success required a nonempty passing test suite. Both Dafny arms also had to verify and compile the core. SDD additionally required spec files, at least one invariant, source and test links, a successful lock and strict verification. The hidden checks never entered model feedback. A project that failed to build received no behavioral score. We measured functional delivery, without assigning points for prose, style or number of tests.

| Model | Task | Python | Dafny + Python | SDD + Dafny + Python |
| --- | --- | --- | --- | --- |
| Claude Opus 4.8 | Calendar | 2 | 1 | Incomplete |
| Claude Opus 4.8 | Overlap | Hidden failure | 1 | 1 |
| Claude Opus 4.8 | Limiter | 1 | 2 | 1 |
| Gemini 3.1 Pro Preview | Calendar | 1 | 2 | Build failed |
| Gemini 3.1 Pro Preview | Overlap | 1 | 1 | 2 |
| Gemini 3.1 Pro Preview | Limiter | 1 | 1 | 1 |
| DeepSeek V4 Pro | Calendar | Hidden failure | Build failed | Build failed |
| DeepSeek V4 Pro | Overlap | Hidden failure | Test error | Test error |
| DeepSeek V4 Pro | Limiter | 2 | Build failed | Build failed |

A number is the attempt on which a project passed both local and hidden checks. All projects stopped at local success or the fifth attempt. A hidden failure means the model passed its own suite first.

The most direct comparison is between the two Dafny columns on the same model and task. SDD delivered 4 of the same six libraries as Dafny alone. It added no new deliveries. The SDD column also has additional acceptance checks. Failures involved the Dafny build or Python integration as well as SDD evidence. Claude used the full 12,000-token output allowance without returning a file on all five SDD calendar attempts.

## Did the skill itself help?

Holding Dafny fixed gives the clearest comparison. Each pair has the same task and model. The Python comparison also changes the implementation language, build process and proof obligations.

| SDD against | Both delivered | Only SDD | Only comparison | Neither |
| --- | ---: | ---: | ---: | ---: |
| Dafny alone | 4 | 0 | 2 | 3 |
| Plain Python | 3 | 1 | 3 | 2 |

For the 4 model and task pairs that delivered in both formal workflows, the same six faults per task were used for test scoring. The proof probe independently replaced the core once per project.

| Matched deliveries | Test defects caught | Wrong cores rejected by verifier | Total API cost for these pairs |
| --- | ---: | ---: | ---: |
| Dafny alone | 20/24 | 1/4 | $0.448 |
| Dafny + SDD | 20/24 | 1/4 | $0.615 |

Gemini with SDD caught the empty-shift fault that its Dafny-only tests missed. On the limiter, the SDD suite gained the oversized-cost case but missed two faults affecting prior carry and rejected requests. Claude’s overlap and limiter suites detected the same number of faults in each arm.

Across matched deliveries, SDD produced 671 lines across all submitted files, including prose and tests, versus 478 without it. There were 49 marker occurrences with SDD and 0 without. Repeated markers count separately. Every delivered SDD project supplied machine-checked links between requirements, source, tests and named proofs. That is a concrete traceability benefit. We did not measure reviewer speed or time to make future changes. No project that otherwise passed the build and unit tests failed solely on the extra SDD checks. The evidence does not establish that the checks themselves caused lower delivery.

## Cost per delivered library

| Model | Delivered | Requests | Total USD | USD per delivery |
| --- | ---: | ---: | ---: | ---: |
| Claude Opus 4.8 | 7/9 | 15 | 2.959 | 0.423 |
| Gemini 3.1 Pro Preview | 8/9 | 15 | 0.540 | 0.067 |
| DeepSeek V4 Pro | 1/9 | 35 | 0.288 | 0.288 |

OpenRouter reported $3.787 for this study. Cost per delivery includes every failed attempt in all three workflows. Model settings differed across families. These are observed costs for the task mix above.

## What went wrong

- **Calendar.** DeepSeek's Python calendar passed 21 tests but missed 305 of 3,387 hidden cases. Starting on Tuesday (day 1), four working days backward is Wednesday (day −5). It returned Friday (day −3). It adjusted a result on a weekend but missed a weekend crossed on the way.
- **Shift overlap.** Claude's Python version accepted int subclasses in all four arguments. DeepSeek validated each argument's range immediately after its type, so an invalid start hid a later type error. Both libraries passed their own tests. Their suites even caught all six selected mutations, showing why these finite mutation scores need independent checks.
- **Rate limiter.** All three Python libraries and the four working Dafny projects passed 12,402 cases each. DeepSeek's two formal projects failed to build. In the SDD project, an external method annotation produced a warning that prevented translation even though verification reported zero errors.

## What did the proofs exclude?

We separately replaced one public Dafny implementation in each delivered formal library, retaining the original contracts and lemmas. The calendar returned the input for zero and otherwise a Monday one week before or after the input's Monday, ignoring the magnitude. Overlap always returned zero. Admission always rejected and returned zero balance and carry. These are deliberately wrong implementations. We checked verification first, then ran the submitted tests on mutants that verified.

**8 of 10 wrong implementations still verified**, including 3 of 4 with SDD and 5 of 6 with Dafny alone. Every surviving mutant failed its own Python suite. Both Claude limiter contracts rejected the always-reject implementation.

A second rate-limiter experiment kept the admission decision and balance but always returned zero carry. Only Claude's Dafny-only postcondition rejected the change. The other three mutants verified and failed the submitted Python tests. For example, with capacity 3, period 5, no initial tokens or carry, elapsed 2 and cost 1, rejection must retain carry 2. A carry bound alone accepts zero.

We also ran the submitted Python tests against a reference API and six independent single-defect variants per task. Among delivered projects, Python tests caught 29/36, Dafny-only projects caught 28/36 and SDD projects caught 20/24. The denominators differ because the sets of delivered projects differ. The CSV lists missed defects. A failed reference run invalidates a mutation score.

## Interpretation

The evidence supports asking for contracts that distinguish correct results from plausible wrong ones. For overlap, require that identical shifts overlap for their full duration. For the calendar, specify how many working days lie between input and output. For admission, specify the exact new balance and carry in addition to their bounds. Keep input validation and generated-code integration under independent tests.

This is a small descriptive study with one run per combination. Fixed budgets, prompt order, model variability and Python binding errors matter. The runner supplied automated diagnostics and file edits. It did not provide an unrestricted interactive shell or measure long-term maintenance. Passing the CLI also does not establish that an agent performed every review step in the skill.

See the [per-project results](results.csv), [protocol and scoring](protocol.md), [task briefs](tasks.json), [hidden cases](check.py) and [mutations](mutations.py).
