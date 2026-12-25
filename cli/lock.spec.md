# Lock rows

Source: lock.dfy

## Invariants

- [canonicalRow] Accept only 40 or 64 lowercase hexadecimal bytes of the expected width, followed by a relative path. Reject NUL and carriage return at every position, empty components, dot and parent components. Reject the lock itself and keys that do not strictly increase.
- [projection] Select every valid row in a full check. Within a scope keep declared inputs and local specs only.
