# Attachment precedence

Depends: attachment.spec.md
Source: replay/candidate.go
Source: property.dfy
Test: property.dfy

choice between plain fallback and a single filename* after successful or failed decoding. Inputs plain Option String, encoded Option (Option String) for presence and decode result, numbered assembly Option String, unique keys. Output Option String.

## Invariants

- [attachmentSinglePriority] Whenever filename* is present the output equals its decoded value on success, including an empty string, and the plain option on failure, regardless of numbered assembly.
