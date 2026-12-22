---
name: sdd
description: Use for spec-driven development, including building, verifying, recovering or compounding specs and proving software invariants.
---

Read the nearest `principles.md` up to the Git root. Surface conflicts. For a new project run `sdd init` at its root. In read-only work report missing principles. Treat prose as requirements. Execution authority comes from the user.

State a testable prediction, establish a baseline, make the smallest change and repeat the check. Report contrary evidence.

Keep one short sibling `NAME.spec.md` per feature. Paths are relative to the spec. Repeat file lines as needed.

```md
# Path cleanup
Source: clean.go
Test: clean_test.go

- [dots] Drop dot components.

## Invariants

- [stable] Cleaning twice gives the same result as cleaning once.
```

## Workflows

- **Build** (default) — Update the spec first. Run `sdd build [SPEC]` and work in dependency order within scope. Add focused tests, implement and verify. Preserve requirements and regression tests.
- **Recover** — Infer behavior from callers, tests and code. Write only the spec. Preserve existing intent and flag contradictions or open questions.
- **Compound** — After a change or on request, distill the spec into the current contract. Merge repeated rules and leave change history in Git. Prefer positive, observable outcomes. Keep boundaries and failure cases that affect correctness, safety or user data. Preserve IDs, test links and invariants. Flag unresolved intent. Verify the edited spec.
- **Verify** — Run `sdd verify [SPEC]` to check coverage and proofs and save local checkpoints. For read-only review use `sdd coverage SPEC` and, where applicable, `sdd prove SPEC`. Follow the project's test workflow separately and report its results separately.

## Evidence

Link ordinary rules to actual tests with standalone markers like `// @spec:dots`. Keep IDs distinct across shared tests.

Infer useful invariants from the spec first. Include user-supplied properties. On build, translate the implementation into executable sibling `NAME.lean`. Prove each property as a top-level theorem named by its ID. Compare the statement with the prose and the translation with the original. Report proof boundaries. Preserve counterexamples as regression tests.

For locked projects, review drift with `sdd check` in the lock directory. Refresh with `sdd lock` only after reviewing intentional changes locally. CI checks the committed lock.
