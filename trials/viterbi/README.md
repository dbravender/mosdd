# Signal Trail

A noisy tracker sees a skier near one of two lifts at each time step. Local readings flicker between lifts. Switching lifts costs five points, so a single bad reading can be cheaper than a round trip.

Run from this directory with Python 3.10+ and Dafny 4.11.0 on PATH. There are no third-party Python packages.

```sh
python3 decoder.py < example.json
# {"cost": 8, "route": [0, 0, 0, 1, 1]}
python3 -B -m unittest -v test_decoder
```

[The example](example.json) gives each lift an observation penalty at each time. Taking every local minimum gives 0 → 1 → 0 → 1 → 1, costing 15 in switches. The optimal route pays 3 for the second observation and 5 for a single switch. Try changing both switching costs to 1 on stdin.

```sh
echo '{"moves":[[0,1],[1,0]],"observations":[[0,9],[3,0],[0,9],[9,0],[9,0]]}' | python3 decoder.py
```

## How the decoder works

For each time t and state i, store the cheapest remaining cost starting at i. The last row is just its observation penalties. Work backward using

```text
D[t,i] = observations[t,i] + min_j (moves[i,j] + D[t+1,j])
```

Keep the smallest minimizing successor j for each cell. Pick the cheapest first state, then follow those choices forward. The first differing state determines lexicographic order, so choosing the smaller index on each suffix tie gives the smallest optimal route. Only two cost rows and the successor table are needed. For T readings and S states this takes O(T S²) cost operations and O(T S) space.

## What SDD checks

Start with [principles](../../principles.md) and the [contract](decoder.spec.md). The initial prediction was exact agreement with enumeration on all 16 binary move matrices crossed with 85 binary traces of length zero through three.

* From the repository root, the [extended test suite](../../README.md#this-repository) includes the Python tests. They enumerate every possible route on those 1,360 inputs, compare Python costs and tie-broken routes, and run the executable Dafny score on the same inputs. They also exercise 100 seeded three-state problems, a 10,000-step trace and the JSON interface.
* From the repository root, `mosdd trials/viterbi` checks the lock, rule links and [Dafny proofs](decoder.dfy). The two theorems together prove the minimum cost for any nonempty finite state range and finite trace of natural-number penalties. The model uses the recurrence without memoization. Python's table, route reconstruction, tie breaking and JSON handling are covered by tests, not these proofs.
