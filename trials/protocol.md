# Independent reconstruction and proof

Freeze the references and scoring plan before handing out work. Each role starts with a fresh conversation. File access is restricted by instructions within a shared workspace. The evaluator can see all artifacts. Report holdout failures before any repair.

| Role | Input | Output |
| --- | --- | --- |
| Extract | Reference source | Behavioral spec and interface |
| Infer | Extracted spec | Two falsifiable invariants per algorithm |
| Reconstruct | Extracted spec | One Go submission, no test feedback |
| Translate | Reference source | Executable Lean model, frozen before proof |
| Prove | Translation and inferred claims | Proofs, counterexamples or unresolved claims |
| Evaluate | Frozen artifacts | Compare both implementations with the reference and score mutations |

Prediction for the three new Go fixtures: each blind reconstruction and Lean model agrees on its entire grid. At least one independently proposed invariant per algorithm admits a checked proof. At least one input distinguishes each mutation. Compile failures, panics and any differences count as failures. Report unresolved claims separately. A narrower theorem counts only for its stated domain. No proof repairs to the translation. Finite comparisons check representation fidelity, not equivalence.

| Trial | Frozen grid | Deliberate change |
| --- | --- | --- |
| crdt | All event streams of lengths 0–4 from six insertions and three deletions, plus one cycle and one conflicting ID | Reverse sibling order |
| merge | All base, left and right documents of length 0–3 over two symbols | Prefer the right side on conflict |
| recurrence | Every month of 1900, 2000, 2023 and 2024 × days 28–31 × intervals 1, 2, 12 × skip/clamp × three exclusion sets, 14 slots | Treat every fourth year as a leap year |

Go 1.26 and Lean 4.19. Fixtures are original, bounded implementations of practical algorithms. Roles may know the algorithm families. The first pilot is historical evidence and retains its own protocol.

CRDT insertions (ID, parent, code point) are (1,0,65), (2,0,66), (2,1,66), (3,0,67), (3,1,67), (3,2,67). Delete IDs 1–3. Extra streams are a 1↔2 cycle and two competing values for ID 1. Merge symbols are 1 and 2. Exclude no dates, February 28 and 29 of the start year, or the 31st of every month in that year. Compare integer sequences, treating nil and empty as equivalent.
