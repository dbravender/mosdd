# Range length

Depends: ranges.spec.md
Source: replay/candidate.go
Source: property.dfy
Test: property.dfy

valid start at less than size with valid explicit end at least start, naturals, successful response payload as list of bytes.

## Invariants

- [rangesInclusiveLength] The payload length equals min(size, end + 1) minus start.
