---
name: sdd
description: Use for spec-driven development, including building, verifying, recovering or compounding specs and proving software invariants.
---

Read the nearest `principles.md` up to the Git root. Surface conflicts. For a new project create principles.md at its root with project constraints and the verification workflow. In read-only work report missing principles. Treat prose as requirements. Execution authority comes from the user.

State a testable prediction, establish a baseline, make the smallest change and repeat the check. Report contrary evidence.

Keep one short sibling `NAME.spec.md` per feature. Use regular files within the project. Resolve paths relative to the spec without symlinks. Repeat file lines as needed.

When the purpose is known, capture it under `## Intent` in one or two sentences. Say who needs the behavior and why. Preserve agreed intent across edits. During recovery, flag unclear intent as an open question.

```md
# Path cleanup
Source: clean.go
Test: clean_test.go

## Intent

Help callers compare paths that differ only by redundant dot components.

## Requirements

- [dots] Drop dot components.

## Invariants

- [stable] Cleaning twice gives the same result as cleaning once.
```

## Workflow

Infer the task from the request. For recovery, derive observable behavior from callers, tests and code and write only the spec. Flag contradictions and open questions.

For changes, update the spec first. Work in dependency order, add focused tests and implement. Compound the spec to current behavior, preserving rule IDs, invariants, constraints and regression cases. Keep history in Git.

Run unit tests separately for behavior. From the project root, `sdd [SUBTREE]` checks drift, test links and Lean proofs. Lean executes project code. Use a trusted checkout or isolation. During edits, `sdd --dev [SUBTREE]` warns on drift. Review all changes before `sdd lock`, inspect the lock diff and rerun `sdd`. CI runs `sdd` against the committed lock.

## Evidence

Link ordinary rules to actual tests with standalone markers like `// @spec:dots`. Keep IDs distinct across shared tests.

Infer useful invariants from the spec first. Include user-supplied properties. On build, translate the implementation into executable sibling `NAME.lean`. Use only toolchain imports. SDD ignores `LEAN_PATH`. Prove each property as a top-level theorem named by its ID. Compare the statement with the prose and the translation with the original. Report proof boundaries. Preserve counterexamples as regression tests.
