# Resolve an email attachment name

Source: attachment.go
Source: attachment.dfy
Test: attachment_test.go
Test: attachment.dfy

Input is a sequence of already parsed, lowercase filename parameters. Distinguish absent, present (even empty) and conflicting duplicates.

- [duplicate] Reject unequal values for the same key. Identical repeats are harmless.
- [single] Prefer filename* over numbered pieces. Decode percent escapes after the charset and language delimiters for UTF-8 or US-ASCII, case insensitive. Preserve literal plus. On failure fall back only to plain filename.
- [parts] Otherwise concatenate consecutive parts starting at zero, preferring plain over encoded at each index. Decode encoded part zero like filename*, later parts as percent escapes. Invalid encoded parts contribute empty strings. Use plain filename only if part zero is absent.

## Invariants

- [gap] Once a numbered part is missing, later pieces cannot affect the assembled prefix.
