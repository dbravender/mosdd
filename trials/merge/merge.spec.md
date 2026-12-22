# Three-way line merge

Source: reference.go
Source: candidate.go
Test: grid_test.go

In Go package `trial`, implement `func Candidate(base, left, right []int) []int`. Positive integers represent lines. Leave inputs unchanged and return independent storage.

- [copy] Compare by elements, treating nil and empty as equal. If left equals right or right equals base, clone left. Otherwise if left equals base, clone right. Cloning preserves nilness.
- [edit] Otherwise model each branch as one replacement. Strip its longest common prefix with base, then the longest common suffix of the remainders. Replace the remaining half-open base range with the remaining branch lines.
- [combine] Order edits by base start. If starts differ and the earlier range ends at or before the later start, apply both at their original base coordinates, retaining untouched lines. Return nil for an empty combined result.
- [conflict] In all other cases, including equal starts, return zero, all of left, zero, all of right, zero in that order.
