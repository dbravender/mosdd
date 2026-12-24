# Resume a download

Source: ranges.go
Source: ranges.dfy
Test: ranges_test.go
Test: ranges.dfy

A GET for an in-memory file has zero or one byte range. Compare status, Content-Range and successful body bytes.

- [syntax] Absent or empty byte list gives a full 200. Require bytes= and a hyphen otherwise. Trim horizontal whitespace around endpoints. Parse signed 64-bit decimal allowing leading plus. Malformed ranges give 416 without Content-Range.
- [start] For a nonnegative start at or beyond EOF, skip end validation. Return 416 with bytes */size except on empty files, which return 200. Otherwise use the inclusive end, rejecting reversed bounds and clipping missing or excessive ends.
- [suffix] A missing start requests the last N bytes, capped at the file length. Reject missing or negative N. A zero suffix selects zero bytes.
- [partial] A selected interval returns 206, the selected bytes and bytes start-end/size, even when the selection is empty or covers the entire file.

## Invariants

- [suffixBound] A clipped suffix begins within the file or at EOF and ends exactly at EOF.
