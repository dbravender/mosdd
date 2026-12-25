# SDD trials

[Commit and repair study](repairs/README.md) compares model responses to the same four drafts with the previous and current Git checks.

[Longitudinal study](longitudinal/README.md) follows the payment calculator through ten changes and measures silent regressions.

[Mutation and maintenance retest](libraries/retest/README.md) compares 27 new libraries and 27 changes to existing libraries.

[Library study](libraries/README.md) compares 27 projects with repeated build and test feedback on three tasks.

[Grid library comparison](grid/README.md) tests three models with Python, Dafny and Dafny plus SDD.

Run the [repository tasks](../README.md#this-repository) `test` and `check` from the parent directory. Go 1.26 and Python 3.10+ run the tests. Dafny 4.11.0 checks all 18 trial models. The CLI compatibility tests still use Lean 4.19.

[Python requirement changes](python.md) covers adding Conjured inventory, bundle discounts and HTML receipts to two MIT teaching projects.

## What the proofs cover

Seven grids use [model.py](model.py) to build the actual Dafny definitions for Python in temporary directories and compare their results with independent implementations. Ten files have compiled Dafny example tests. The hidden-deal trial exercises its own Python adapter. The Go comparison counts below describe the original experiments. They do not measure proof coverage.

| Trial | Claim checked in Dafny | Boundary |
| --- | --- | --- |
| [Cleanup](clean/laws.dfy) and [relative paths](clean/property.dfy) | Normal form, replay, cancellation, parent order, nonempty output, rootedness and whole-string stability | The original Lean stability proof stopped at components. Replacing its renderer with an empty string left the proofs intact. The path grid maps byte FF to a distinct name. |
| [Glob](glob/property.dfy) | A pattern without slash in the restricted alphabet cannot match a slash-containing name | Character classes, escapes and syntax errors remain outside the model. Positive matches guard against always returning false. |
| [Hex escapes](unquote/property.dfy) | Successful decoding consumes two bytes. Valid digits must succeed. | Only the fixed hex prefix with quote zero is modeled. |
| [CSV](csv/csv.dfy) and [length](csv/property.dfy) | CR pairing and payload length | The two independent fragments start inside a quoted CRLF field. Examples check byte order. |
| [Attachments](attachment/attachment.dfy) and [priority](attachment/property.dfy) | First gap stops assembly. Single encoded values take precedence even when empty. | Slots are decoded already. Duplicate handling and decoding remain in Go. |
| [Ranges](ranges/ranges.dfy) and [length](ranges/property.dfy) | Suffix bounds and inclusive slice length | Successful parsed requests only. No HTTP syntax or status proof. |
| [Inventory](inventory/inventory.dfy) | Exact daily decay and the original doubling law | Always returning zero satisfies doubling alone. Classification and other item types stay in Python. |
| [Checkout](checkout/checkout.dfy) | The count is a minimum and shifts by k | A maximum also shifts by k. The proof assumes grouped natural totals and excludes prices and rounding. |
| [Text](crdt/crdt.dfy) | Permutation invariance and removing the targeted pair while retaining descendants | A separate deletion specification checks the output order. The grid checks traversal and conflict resolution. |
| [Merge](merge/merge.dfy) | Unchanged right branch and exchange including literal conflict markers | The laws alone do not determine which edits conflict. Go tests cover storage and nilness. |
| [Recurrence](recurrence/recurrence.dfy) | Clamping, splitting and both century cases | Always skipping February 29 passed the old negative century check. The positive case requires a leap-century date. |
| [Decoder](viterbi/decoder.dfy) | The minimum is attainable and bounds every valid route | Route cost is stated independently of the scorer. Tie breaking and the optimized table remain Python test obligations. |

## Building from a spec

### Uniform hidden deals

[Woodlanders](hidden/hidden.spec.md) samples the unseen cards in Trickster’s Table. Keep the observer’s hand and public cards out of the pool. Pass the three opponent hand sizes and the talon size, then one five-bit void mask per opponent. The [adapter](hidden/sampler.py) sorts card IDs so the result cannot depend on their original positions.

With cards 0, 10 and 20, one slot per opponent and the third opponent unable to take card 10, the first two destinations for card 0 each leave one legal completion. The third leaves two. Picking a destination uniformly would give the four deals probabilities 1/3, 1/3, 1/6 and 1/6.

The [Dafny implementation](hidden/hidden.dfy) counts completions and assigns each branch a consecutive range of ranks of that size. It reuses subtrees for identical remaining cards and capacities. The proofs show that every valid rank yields a legal deal and every legal deal has exactly one rank. A uniform rank therefore gives each deal probability 1/4 in this example. Python supplies the random rank. The proof assumes accurate public constraints and says nothing about how likely a player was to choose an observed move.

Run the [exhaustive comparison](hidden/test_sampler.py) from the repository root. It checks all 10,240 combinations of capacities and relevant void masks for three distinct suits, plus a full 38-card hidden pool.

```sh
dafny build -t:py -o cli/target/hidden trials/hidden/hidden.dfy
(cd trials/hidden && PYTHONPATH=../../cli/target/hidden-py python3 -B -m unittest test_sampler)
```

### Exact payment allocation

[Exact payment allocation](money/money.spec.md) uses the [Dafny definition](money/money.dfy) through a [checked Python entry point](money/payments.py). It splits CAD or USD cents equally, assigning one extra cent to each of the first recipients until the remainder is gone. The proofs cover the sum, currency, order and fairness. The compiled Python test checks invalid inputs, zero shares and a payment exceeding 64 bits. Callers supply a stable recipient order. The adapter rejects non-integer cents and counts (including booleans) and unknown currencies. The trial does not move funds or perform currency conversion.

Run the [payment example](../README.md#this-repository) with `test-money` from the repository root. It runs the Dafny examples and [Python unit tests](money/test_money.py) against the same generated module in a temporary directory. The Python tests use fixed expected amounts and check the currency of each share.

[Signal Trail](viterbi/README.md) uses Viterbi decoding to reconstruct a skier’s route from noisy observations. The Python decoder and Dafny model are checked against exhaustive search on 1,360 inputs. Dafny proves that the model’s minimum cost is attainable and no valid route costs less.

## Independent recovery

[Protocol and frozen grids](protocol.md). Fresh agents extracted behavior, inferred claims, rebuilt Go code, translated references and proved claims. The evaluator saw everything. Each Go submission and Lean translation agreed with its reference on every row.

| Trial | Inputs | Inputs catching the mutation | Blind proof scope |
| --- | ---: | ---: | --- |
| [Replicated text](crdt/crdt.spec.md) | 7,383 | 1,350 | Event order and deletion visibility |
| [Three-way merge](merge/merge.spec.md) | 3,375 | 1,978 | Unchanged branch and exchanging branches |
| [Monthly recurrence](recurrence/recurrence.spec.md) | 3,456 | 32 | Clamping on days 1–28 and splitting a schedule |

The three references are purpose-built. Merge allows one replacement per branch. Recurrence uses dates only. The text algorithm resolves an event set from scratch. Each case had one blind reconstruction. Counts measure these inputs, not independent samples of agent performance.

The original Lean proofs and their Dafny replacements compare sequences. The original claims in Git commit `94a7f07` included Go slice nilness. We scored sequence equality as planned and separately checked nilness in Go on every row, with zero differences. The proofs cover the sequence portion only.

**Counterexample.** Replacing the Gregorian rule with “every fourth year” produced 1900-02-29. Both original Lean proofs still passed on that model. The additional [century theorem](recurrence/recurrence.dfy) rejects it. This third claim was written after evaluation.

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
cp -R go.mod model.py internal crdt merge recurrence "$d/"
cd "$d"
sed -e '/^type Event/d' -e 's/func Reference/func Candidate/' -e 's/sort.Ints(ids)/sort.Sort(sort.Reverse(sort.IntSlice(ids)))/' crdt/reference.go > crdt/candidate.go
sed -e 's/func Reference/func Candidate/' -e '/return slices.Concat(\[\]int{0}/s/return .*/return slices.Clone(right)/' merge/reference.go > merge/candidate.go
sed -e 's/func Reference/func Candidate/' -e 's/ \&\& (y%100 != 0 || y%400 == 0)//' recurrence/reference.go > recurrence/candidate.go
go test -count=1 -v ./crdt ./merge ./recurrence
```

Git preserves the initial references at `71d754b`, the separate translations and claims at `94a7f07`, and the earlier trials' independent fragments and submissions at `c17f9d6`. Commit `96dbd68` preserves the Lean proofs and original comparison harnesses. The Dafny versions are a follow-up experiment.
