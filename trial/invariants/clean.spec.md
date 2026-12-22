# Path normalization

Depends: ../blind/clean.spec.md
Test: ../blind/invariants_test.go

- [bridge] The translated cleaner agrees with the original on the path grid.

## Invariants

- [normal] Only relative paths may retain parent components, all at the front. Empty and dot components disappear.
- [stable] Cleaning the result again changes nothing.
- [resume] With the same root flag, cleaning a component prefix early leaves the final result unchanged.
- [appendName] Appending an ordinary name extends the clean path by that name. A following parent cancels it.
