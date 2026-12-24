# Recover the least-cost hidden route

Source: decoder.py
Source: example.json
Source: ../model.py
Source: decoder.dfy
Test: test_decoder.py

## Intent

Help skiers review their route without mistaking a single noisy reading for a round trip between lifts.

## Requirements

- [input] decode(observations, moves) accepts lists of rows. moves is a nonempty square matrix. Every observation row has the same width. Entries are nonnegative integers excluding booleans. Reject invalid inputs with ValueError even for an empty trace.
- [score] Return (cost, route). Choose one zero-based state per observation. Minimize the sum of observation penalties plus moves[previous][current] for adjacent states. There is no initial or final transition. An empty trace returns (0, []).
- [ties] Return the lexicographically smallest entire route among equal-cost solutions. With moves [[1,0],[0,1]] and two all-zero observations choose [0,1], even though [1,0] ends lower.
- [scale] Use backward dynamic programming with one decision per time and previous state, O(T S²) cost operations and O(T S) auxiliary space for T steps and S states. Handle long traces without recursion or input mutation.
- [cli] python3 decoder.py reads one JSON object with exactly observations and moves from stdin. Emit a JSON object with cost and route. The bundled example costs 8 and yields [0,0,0,1,1]. On malformed input write a diagnostic to stderr, no stdout, and exit 2.
- [bridge] Compare Python cost and route to exhaustive search on every binary two-state matrix and trace of length 0 through 3. Compare Dafny costs on those same 1,360 cases.

## Invariants

- [lowerBound] For every nonempty finite state range, the recurrence score is at most the cost of every valid route through all observations.
- [attained] Some valid full-length route has exactly the recurrence score, including for zero observations.
