# Python change trials

Two MIT-licensed teaching projects by Emily Bache. Exact starter subsets and license notices are in each directory.

| Trial | GitHub revision | Change brief |
| --- | --- | --- |
| [Inventory](inventory/) | [Gilded Rose](https://github.com/emilybache/GildedRose-Refactoring-Kata/tree/d6407909c73b2ba61bfa7568af0d9bdce1902fd5/python) | [Upstream requirements](https://github.com/emilybache/GildedRose-Refactoring-Kata/blob/d6407909c73b2ba61bfa7568af0d9bdce1902fd5/GildedRoseRequirements.md) |
| [Checkout](checkout/) | [Supermarket Receipt](https://github.com/emilybache/SupermarketReceipt-Refactoring-Kata/tree/c72d68abd77a417f84193b72a3b8d14177336066/python) | [Upstream requirements](https://github.com/emilybache/SupermarketReceipt-Refactoring-Kata/blob/c72d68abd77a417f84193b72a3b8d14177336066/README.md) |

Prediction: the starters preserve existing behavior but fail the feature checks. Each first blind candidate should pass both. One agent extracts the baseline contract from production files only. Each fresh implementer receives that contract and the change brief, with no access to source, tests, URLs or results. Keep the protected Item definition and unchanged checkout collaborators from the starter. Score the daily update and the two replaced checkout modules. Blinding is instruction-based. These public exercises may be familiar.

Score regressions separately from new behavior. Inventory compares each daily transition against the starter for existing categories and arithmetic expectations for Conjured. Checkout compares legacy receipt rows, discounts, totals and text with the starter, checks complete bundles independently, then checks visible HTML content, formatting and escaping. Freeze the evaluator before implementation. Use Python standard library tests. Keep first attempts intact and label repairs. The exercises define the features, while the evaluator supplies missing API and input conventions in each change brief.
