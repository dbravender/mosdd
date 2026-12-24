# Relative paths

Depends: clean.spec.md
Source: property.dfy
Test: property.dfy

relative path consisting of ordinary nonempty names (abstract tokens), dot and parent. Output normalized components (empty list for current directory).

## Invariants

- [cleanParentPrefix] Every surviving parent precedes every ordinary name in the normalized output.
