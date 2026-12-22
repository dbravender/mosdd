# Shell pattern matching

Recovered from Go 1.26.0, src/path/match.go. Match(pattern, name string) returns (bool, error).

Source: match.go
Test: match_test.go

- [whole] Match the entire name, case sensitively, with no path normalization. Literals compare byte for byte. Backslash quotes the next byte. Empty matches only empty.
- [wild] Outside classes, ? consumes one UTF-8 rune and * consumes zero or more bytes. Neither crosses /. Repeated stars act as one. A bad UTF-8 byte decodes as one replacement rune.
- [choice] Between stars, commit to the earliest matching span. A final span must reach the end, so retry later starts if necessary. A star may end inside a multibyte rune.
- [class] A bracket class consumes one rune, including / if selected. Union its singletons and inclusive rune ranges. Leading ^ inverts membership. Descending ranges are valid but empty. Stars and question marks inside are ordinary.
- [syntax] Always return false and ErrBadPattern for malformed syntax, even after an earlier mismatch. Reject dangling escapes and empty or unterminated classes. Each class endpoint is one valid UTF-8 rune, optionally backslash-quoted. Raw - and ] cannot be endpoints. Outside classes arbitrary literal bytes are valid.

Compatibility note: byte offsets and early commitment describe the observed implementation. They may be incidental to this version.
