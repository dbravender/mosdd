# SDD trials

Run `make test` and `make check` from the parent directory. Go 1.26 and Python 3.10+ run the tests. Lean 4.19 checks the proofs.

[Python requirement changes](python.md) covers adding Conjured inventory, bundle discounts and HTML receipts to two MIT teaching projects.

## Building from a spec

[Signal Trail](viterbi/README.md) uses Viterbi decoding to reconstruct a skier’s route from noisy observations. The Python decoder and Lean model are checked against exhaustive search on 1,360 inputs. Lean proves that the model’s minimum cost is attainable and no valid route costs less.

## Independent recovery

[Protocol and frozen grids](protocol.md). Fresh agents extracted behavior, inferred claims, rebuilt Go code, translated references and proved claims. The evaluator saw everything. Each Go submission and Lean translation agreed with its reference on every row.

| Trial | Inputs | Inputs catching the mutation | Blind proof scope |
| --- | ---: | ---: | --- |
| [Replicated text](crdt/crdt.spec.md) | 7,383 | 1,350 | Event order and deletion visibility |
| [Three-way merge](merge/merge.spec.md) | 3,375 | 1,978 | Unchanged branch and exchanging branches |
| [Monthly recurrence](recurrence/recurrence.spec.md) | 3,456 | 32 | Clamping on days 1–28 and splitting a schedule |

The three references are purpose-built. Merge allows one replacement per branch. Recurrence uses dates only. The text algorithm resolves an event set from scratch. Each case had one blind reconstruction. Counts measure these inputs, not independent samples of agent performance.

Lean proves claims about lists of natural numbers. The original claims in Git commit `94a7f07` included Go slice nilness. We scored sequence equality as planned and separately checked nilness in Go on every row, with zero differences. The proofs cover the sequence portion only.

**Counterexample.** Replacing the Gregorian rule with “every fourth year” produced 1900-02-29. Both original Lean proofs still passed on that model. The additional [century theorem](recurrence/recurrence.lean) rejects it. This third claim was written after evaluation.

## Earlier trials

The [pilot](glob/PILOT.md) compared prompts. The [follow-up](followup.md) used fresh agents to infer and prove one property per restricted domain. Those six models were checked by Lean. Their equivalence to Go remains unproved. The earlier [path experiment](clean/laws.spec.md) compares a separate translation against Go.

| Trial | Go comparisons | Independent property |
| --- | ---: | --- |
| [Path cleanup](clean/clean.spec.md) | 137,257 | [Surviving parents precede names](clean/property.spec.md) |
| [Glob](glob/match.spec.md) | 2,088,136 | [Slash rejection](glob/property.spec.md) |
| [Escape decoding](unquote/unquote.spec.md) | 267,308 | [Hex escape consumption](unquote/property.spec.md) |
| [CSV](csv/csv.spec.md) | 17,730 | [Escaped payload length](csv/property.spec.md) |
| [Attachments](attachment/attachment.spec.md) | 4,369 | [Filename precedence](attachment/property.spec.md) |
| [Download ranges](ranges/ranges.spec.md) | 1,341 | [Clipped byte count](ranges/property.spec.md) |

The last three blind submissions matched the same grids as the source-informed implementations. Simpler controls missed 11,583, 2,342 and 82 inputs respectively. The [original glob experiment](glob/pilot/RESULTS.md) is preserved separately.

## Reproduce

From this directory run `go test -count=1 -v ./crdt ./merge ./recurrence`. Each grid compares both implementations directly against its reference. To replay the three mutations in disposable copies, run the following. Expect three failed comparisons.

```sh
d=$(mktemp -d)
cp -R go.mod internal crdt merge recurrence "$d/"
cd "$d"
sed -e '/^type Event/d' -e 's/func Reference/func Candidate/' -e 's/sort.Ints(ids)/sort.Sort(sort.Reverse(sort.IntSlice(ids)))/' crdt/reference.go > crdt/candidate.go
sed -e 's/func Reference/func Candidate/' -e '/return slices.Concat(\[\]int{0}/s/return .*/return slices.Clone(right)/' merge/reference.go > merge/candidate.go
sed -e 's/func Reference/func Candidate/' -e 's/ \&\& (y%100 != 0 || y%400 == 0)//' recurrence/reference.go > recurrence/candidate.go
go test -count=1 -v ./crdt ./merge ./recurrence
```

Git preserves the initial references at `71d754b`, the separate translations and claims at `94a7f07`, and the earlier trials' independent fragments and submissions at `c17f9d6`. The final proof files retain each frozen translation as a byte-identical prefix.
