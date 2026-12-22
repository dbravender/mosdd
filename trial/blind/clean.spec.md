# Clean(path string) string

Source: clean.go
Test: clean_test.go

- [parts] Work lexically on bytes. Only / separates components. Drop empty components and exact dots. Join with one slash.
- [parent] Each .. cancels the last surviving ordinary component if possible. Otherwise preserve it on relative paths and discard it on rooted paths.
- [root] Preserve exactly one initial slash for rooted inputs. Only root ends in slash. Return . for an empty relative result.
