# Visible insertions

Source: reference.go
Source: candidate.go
Source: ../model.py
Source: crdt.dfy
Test: grid_test.go
Test: ../internal/grid/grid.go

In Go package `trial`, implement `func Candidate(events []Event) []int`. The harness provides `type Event struct{ ID, After, Value int }`. Leave events unchanged.

- [insert] For each nonzero ID retain the insertion with the lexicographically smallest (After, Value).
- [delete] Each zero-ID event hides the ID named by After, regardless of event order.
- [visit] Starting at root 0, visit only reachable insertions in depth-first preorder. After names the parent. Visit siblings in ascending ID order and descend through hidden nodes.
- [emit] Return a flat slice of consecutive ID, Value pairs for visible insertions in visit order, or nil if none.

## Invariants

- [eventPermutation] For every finite stream with nonnegative fields, every permutation yields the same output sequence.
- [hideOnlyTarget] For every finite stream with nonnegative fields and positive ID k, appending (ID=0, After=k, Value=0) removes exactly the pair with ID k if present, preserving all other pairs and their order, including visible descendants.
