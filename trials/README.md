# SDD trials

Run commands from this directory. Each trial keeps its spec, implementation, tests and any proofs together. Go 1.26.0 is the reference version. Lean 4.19.0 checks the invariants. All examples run locally.

## Original experiments

| Trial | Question | Evidence |
| --- | --- | --- |
| [Glob recovery](glob/RESULTS.md) | What did the original tests miss? | A Unicode mutation survived all 56 examples and failed 19 generated comparisons. |
| [Blind reconstruction](blind/RESULTS.md) | Did writing the rules help? | Masked brief and detailed prompts yielded different behavior. The named control tied the spec. |
| [Path invariants](invariants/clean.spec.md) | Which properties hold for arbitrary component lists? | [Four proofs](invariants/clean.lean) plus a [Go comparison](blind/invariants_test.go) over 137,257 inputs. |

The blind pilot stays together so its frozen files and relative checksum paths remain intact. Its added path comparison lives beside the original Go file because named Go test files must share a directory. The control submissions are alternatives, so run them separately using the blind trial instructions.

```sh
(cd glob && sdd verify match.spec.md -- go test -count=1 match.go match_test.go)
(cd blind && shasum -a 256 -c frozen.sha256 submissions.sha256 masked/frozen.sha256)
(cd blind && for n in clean match unquote; do sdd verify "$n.spec.md" -- go test -count=1 "$n.go" "${n}_test.go" || exit 1; done)
(cd blind && sdd verify ../invariants/clean.spec.md -- go test -count=1 clean.go clean_test.go invariants_test.go)
```

## Compatibility trials

These are source-informed reconstructions. Compare each against Go 1.26.0 and a simpler control on the same inputs. Predict zero reconstruction disagreements and at least one control disagreement per trial. Count mismatching inputs once each. Keep the grids fixed.

| Trial | Input grid | Control |
| --- | --- | --- |
| [CSV export](csv/csv.spec.md) | Rows of 0–3 fields from 14 values, three separators, two newline modes | Quote only CSV syntax, preserve embedded line breaks |
| [Attachment names](attachment/attachment.spec.md) | 0–3 ordered parameters from 16 choices | Use the last plain filename |
| [Download ranges](ranges/ranges.spec.md) | Sizes 0–8, 12 starts × 12 ends plus five headers per size | Treat any range selecting the whole file as an ordinary 200 |

```sh
for n in csv attachment ranges; do
  (cd "$n" && sdd verify "$n.spec.md" -- go test -count=1 -v "$n.go" "${n}_test.go") || exit 1
done
```

| Trial | Inputs | Control misses | Reconstruction misses | Example |
| --- | ---: | ---: | ---: | --- |
| CSV | 17,730 | 11,583 | 0 | In CRLF mode a lone CR disappears inside a quoted field. |
| Attachment | 4,369 | 2,342 | 0 | An invalid filename* can suppress numbered pieces even if those pieces are valid. |
| Ranges | 1,341 | 82 | 0 | Requesting all bytes explicitly can still yield 206. |

The oracles are Go's `encoding/csv.Writer`, `mime.ParseMediaType` and `net/http.ServeContent` with an in-memory recorder. The range control counts full-body 206 responses, the only cases changed by the proposed status rewrite. Lean checks the CRLF escape loop, assembly after a gap, and suffix clipping. It does not prove the Go translations equivalent. Counts measure these grids only.
