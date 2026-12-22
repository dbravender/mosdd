# Blind reconstruction pilot

Go 1.26.0 on darwin/arm64. [Initial protocol](../PILOT-PROTOCOL.md) and [follow-up design](masked/PLAN.md). The original library implementations were available to the spec writer. Each implementer had a fresh conversation, one submission and no test feedback. Instructions restricted reads. The filesystem itself was shared.

| Task | Spec bytes | Comparisons | Disagreements |
| --- | ---: | ---: | ---: |
| [Clean](../clean/clean.spec.md) | 467 | 137,257 | 0 |
| [UnquoteChar](../unquote/unquote.spec.md) | 1,071 | 267,308 | 0 |
| [Match](match.spec.md) | 1,372 | 477,773 grid + 1,610,307 stress + 56 upstream | 0 |
| Match, name and signature only | 0 | same | 0 |

All three predictions held on these inputs. The control also passed. Familiar standard-library code makes a weak test of whether the specification supplied new information. The Match spec was reused from the earlier pilot. Its upstream cases were hidden from implementers, but the experiment designer had seen them. The grids overlap, and different inputs can exercise the same behavior. Counts are comparisons, not independent replications.

## Does the extra detail help when names are masked?

Two new agents received the same renamed interface. One saw the [brief](masked/brief/task.md) alone. The other also saw the [five recovered rules](masked/full/task.md).

| Prompt | Upstream passes | Grid disagreements / 477,773 | Stress disagreements / 1,610,307 |
| --- | ---: | ---: | ---: |
| Brief | 56/56 | 19 | 498 |
| Brief plus rules | 56/56 | 0 | 0 |

Both grids first disagreed on `*??` against `界`. The [brief implementation](masked/brief/accept.go) converts the name to runes up front. The [detailed implementation](masked/full/accept.go) moves the star one byte at a time. This lets it leave two UTF-8 continuation bytes, each consumed as a replacement rune by a question mark. Go accepts the match. Both are plausible readings of the brief.

The original trial deliberately introduced this kind of change. Here a fresh agent made that choice unprompted. The detailed rules preserved a quirk the upstream cases did not distinguish. Whether the quirk is desirable is a separate product decision. With one generation per condition, this does not estimate reliability or isolate any single sentence's effect.

## Reproduction

From this folder, verify the saved files and rerun the submitted Go code. All implementations are unchanged. The test harness supplies the sentinel errors. These commands use temporary copies so different submissions can implement the same function.

```sh
(cd .. && shasum -a 256 -c pilot.sha256)
(cd ../clean && go test -v -timeout 60s clean.go clean_test.go)
(cd ../unquote && go test -v -timeout 60s unquote.go unquote_test.go)
d=$(mktemp -d)
cp match_test.go "$d/"
sed -e 's/package path_test/package blind/' -e '/\. "path"/d' "$(go env GOROOT)/src/path/match_test.go" > "$d/upstream_test.go"
for file in match.go control/match.go masked/full/accept.go masked/brief/accept.go
do
  echo "$file"
  cp "$file" "$d/candidate.go"
  case "$file" in
    masked/*) printf '\nvar Invalid = ErrBadPattern\nfunc Match(p, n string) (bool, error) { return Accept(p, n) }\n' >> "$d/candidate.go" ;;
  esac
  (cd "$d" && go test -timeout 60s -v candidate.go match_test.go upstream_test.go)
done
```
