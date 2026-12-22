# Visible insertions

Source: reference.go
Source: candidate.go
Test: grid_test.go

In Go package `trial`, implement `func Candidate(events []Event) []int`. The harness provides `type Event struct{ ID, After, Value int }`. Leave events unchanged.

- [insert] For each nonzero ID retain the insertion with the lexicographically smallest (After, Value).
- [delete] Each zero-ID event hides the ID named by After, regardless of event order.
- [visit] Starting at root 0, visit only reachable insertions in depth-first preorder. After names the parent. Visit siblings in ascending ID order and descend through hidden nodes.
- [emit] Return a flat slice of consecutive ID, Value pairs for visible insertions in visit order, or nil if none.
