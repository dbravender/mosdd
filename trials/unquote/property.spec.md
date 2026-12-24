# Hex escapes

Depends: unquote.spec.md
Source: property.dfy
Test: property.dfy

backslash plus x and a list of ASCII bytes, quote zero; return Option (value, remaining bytes).

## Invariants

- [unquoteHexTail] On success the remaining bytes equal the list following x with exactly its first two bytes removed.
