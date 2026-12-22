# Blind recovery pilot • Go 1.26.0

Prediction: all three first submissions compile and agree exactly on the finite grids. Score each task independently. Any compile error, panic, timeout (60s per warm test), wrong result or wrong sentinel fails that task. No fixes or retries. No speed or allocation criterion.

Fresh agents get one spec plus Go interface and submission instructions. No inherited conversation, file reads other than the assigned spec, external sources, tests or tool feedback. A fourth fresh agent gets only the Match interface and task name as a control. Agents may already know Go library behavior. This is instruction-based blinding, not OS isolation. Compare against the installed library. No delegating to equivalent functions.

1. Clean: all sequences of 0–6 components from empty, dot, double dot, triple dot, a, backslash, invalid byte FF, joined by slash. Exact string.
2. UnquoteChar: quote bytes 0, single quote, double quote, backtick. For each, all raw bytes and all escaped bytes with suffix Z, empty and lone backslash, octal 000–777, hex x00–xff, all four-digit u escapes and eight-digit U values 0, 65, D7FF, D800, DFFF, E000, 10FFFF, 110000, FFFFFFFF. Numeric cases have suffix Z. Compare all four fields.
3. Match and control: previous trial's 477,773 pairs plus Go's held-out Match table. Compare bool and error. Add a separate stress set of every pattern up to five tokens from a, /, ?, *, [^a], [/], [a-z], backslash-escaped star against the same 43 names. Report each set separately. Count mismatches even if many share a cause.

Record spec sizes in bytes, first counterexamples, scores and source hashes. Never pool grids as independent statistical evidence.
