# Recovering Go 1.26.0 path.Match

The five rules in [match.spec.md](match.spec.md) came from reading the installed Go source. I wrote the spec before the tests and reconstruction. The reference scans chunks. The reconstruction compiles terms and tracks one retry position. I saw the reference code, so this tests compatibility, not whether a fresh agent could reconstruct the algorithm from the spec alone.

| Implementation | Upstream cases passed | Generated disagreements |
| --- | ---: | ---: |
| Reconstruction | 56/56 | 0 of 477,773 |
| Advance stars by rune instead of byte | 56/56 | 19 of 477,773 |

17 disagreements involved valid UTF-8 names. For example, Go matches `*??` against `界`. The star can consume the first byte, leaving two continuation bytes. Each question mark then consumes one invalid byte as a replacement rune. A whole-rune star cannot do this. Preserve this behavior for Go compatibility. For a new matcher, decide explicitly whether to allow it.

The grid exhausts patterns up to four tokens from a ten-symbol alphabet and names up to two tokens from six symbols. It compares both results and errors against the installed standard library. Longer patterns and ranges have focused examples. The grid is bounded and includes malformed patterns.

## Reproduce from this directory

Check from the SDD root with `mosdd trials/glob/pilot` and run tests separately with `go test -v match.go match_test.go`. For the held-out suite and deliberate mutation, use a temporary directory. The upstream table stays unchanged.

```sh
d=$(mktemp -d)
cp match.go match_test.go "$d/"
cd "$d"
sed -e 's/package path_test/package trial/' -e '/\. "path"/d' "$(go env GOROOT)/src/path/match_test.go" > upstream_test.go
go test -v match.go upstream_test.go
sed 's/start++/_, width := utf8.DecodeRuneInString(name[start:]); start += width/' match.go > rune.go
go test -v rune.go upstream_test.go
go test -v -run TestGrid rune.go match_test.go
```

The last command should fail with 19 differences on Go 1.26.0.
