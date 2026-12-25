# Python change trials

Two MIT-licensed teaching projects by Emily Bache. Exact starter subsets and license notices are in each directory.

| Trial | GitHub revision | Change brief |
| --- | --- | --- |
| [Inventory](inventory/) | [Gilded Rose](https://github.com/emilybache/GildedRose-Refactoring-Kata/tree/d6407909c73b2ba61bfa7568af0d9bdce1902fd5/python) | [Upstream requirements](https://github.com/emilybache/GildedRose-Refactoring-Kata/blob/d6407909c73b2ba61bfa7568af0d9bdce1902fd5/GildedRoseRequirements.md) |
| [Checkout](checkout/) | [Supermarket Receipt](https://github.com/emilybache/SupermarketReceipt-Refactoring-Kata/tree/c72d68abd77a417f84193b72a3b8d14177336066/python) | [Upstream requirements](https://github.com/emilybache/SupermarketReceipt-Refactoring-Kata/blob/c72d68abd77a417f84193b72a3b8d14177336066/README.md) |

Prediction: the starters preserve existing behavior but fail the feature checks. Each first blind candidate should pass both. One agent extracts the baseline contract from production files only. Each fresh implementer receives that contract and the change brief, with no access to source, tests, URLs or results. Keep the protected Item definition and unchanged checkout collaborators from the starter. Score the daily update and the two replaced checkout modules. Blinding is instruction-based. These public exercises may be familiar.

Score regressions separately from new behavior. Inventory compares each daily transition against the starter for existing categories and arithmetic expectations for Conjured. Checkout compares legacy receipt rows, discounts, totals and text with the starter, checks complete bundles independently, then checks visible HTML content, formatting and escaping. Freeze the evaluator before implementation. Use Python standard library tests. Keep first attempts intact and label repairs. The exercises define the features, while the evaluator supplies missing API and input conventions in each change brief.

## First submissions

| Check | Starter | Blind submission |
| --- | --- | --- |
| Existing inventory | Passed | Matched 13,770 transitions and the quality-80 relic |
| Conjured | 4,276 mismatches | Matched all 4,590 transitions |
| Existing checkout | Passed | Matched 60 carts and 180 text receipts, passed the upstream smoke test |
| Bundle discounts | Missing add_bundle | Passed 150 carts with two or three members |
| HTML | Missing print_html | Passed three receipts using escaped text in a pre element |

The [inventory](inventory/inventory.spec.md) and [checkout](checkout/checkout.spec.md) contracts combine the frozen inputs from Git revision 1405eb1. Revision c6982e7 records the first implementations, independent claims inferred from the briefs and translations made from the submissions. A fresh prover received only each translation and claim. Both models remain verbatim at the start of the proof files.

- [Inventory proof](inventory/inventory.dfy). Starting a Conjured item at twice an ordinary item's quality leaves twice the quality after one day at the same sell-in. Python and the compiled Dafny model agreed on 1,530 one-day values.
- [Checkout proof](checkout/checkout.dfy). Adding k units of every member adds exactly k complete sets for natural counts. The resulting savings matched Python on 150 carts with grouped quantities.

These are model proofs. Python tests cover integration, prices and HTML. HTML scoring ignores whitespace and checks a markup-like product name. The new-feature checks are local interpretations of the exercises. Gilded Rose's placeholder test is excluded. One reconstruction per project gives no estimate of improvement over coding directly from the request.

Run the [repository tasks](../README.md#this-repository) `test` and `check` from the MOSDD root. To replay the expected starter failures from this directory, run each command separately.

```sh
(cd inventory && MOSDD_BASELINE=1 python3 -B -m unittest test_change)
(cd checkout && MOSDD_BASELINE=1 PYTHONPATH=starter python3 -B -m unittest test_change)
```
