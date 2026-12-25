# Merge

Source: merge.dfy

## Invariants

- [mergeProgress] For sorted unique rows, skip only matching pairs. At the first difference consume the smaller key, or both rows for a changed value. Stop only when both inputs end.
