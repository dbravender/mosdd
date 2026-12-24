import itertools
import json
from pathlib import Path
import random
import subprocess
import sys
import unittest

from decoder import decode


def exhaustive(rows, moves):
    def cost(path):
        return (sum(row[i] for row, i in zip(rows, path))
                + sum(moves[i][j] for i, j in itertools.pairwise(path)))
    return min((cost(path), list(path))
               for path in itertools.product(range(len(moves)), repeat=len(rows)))


class Decoder(unittest.TestCase):
    # @spec:input
    def test_invalid(self):
        for rows, moves in [([], []), ([], [[1, 2]]), ([[0]], [[0, 1], [2, 3]]),
                            (None, [[0]]), ([0], [[0]]), ([], [None])]:
            with self.assertRaises(ValueError):
                decode(rows, moves)
        for x in (-1, True, 1.5, None, "0"):
            with self.assertRaises(ValueError):
                decode([[x]], [[0]])
            with self.assertRaises(ValueError):
                decode([], [[x]])

    # @spec:score @spec:ties
    def test_counterexamples(self):
        self.assertEqual(decode([], [[5]]), (0, []))
        self.assertEqual(decode([[10**40]], [[7]]), (10**40, [0]))
        self.assertEqual(decode([[0, 1], [9, 0]], [[0, 8], [8, 0]]), (1, [1, 1]))
        self.assertEqual(decode([[0, 0], [0, 0]], [[1, 0], [0, 1]]), (0, [0, 1]))

    # @spec:scale
    def test_long_trace(self):
        rows = [[2, 0]] * 10000
        moves = [[0, 2], [3, 0]]
        self.assertEqual(decode(rows, moves), (0, [1] * 10000))
        self.assertEqual(rows, [[2, 0]] * 10000)
        self.assertEqual(moves, [[0, 2], [3, 0]])

    def test_asymmetric(self):
        rng = random.Random(43)
        for _ in range(100):
            moves = [[rng.randrange(8) for _ in range(3)] for _ in range(3)]
            rows = [[rng.randrange(8) for _ in range(3)] for _ in range(5)]
            self.assertEqual(decode(rows, moves), exhaustive(rows, moves))

    # @spec:cli
    def test_cli(self):
        def run(text):
            return subprocess.run([sys.executable, "decoder.py"], input=text,
                                  capture_output=True, text=True)
        ok = run('{"observations":[[3]],"moves":[[9]]}')
        self.assertEqual(ok.returncode, 0, ok.stderr)
        self.assertEqual(json.loads(ok.stdout), {"cost": 3, "route": [0]})
        demo = run(Path("example.json").read_text())
        self.assertEqual(json.loads(demo.stdout), {"cost": 8, "route": [0, 0, 0, 1, 1]})
        for text in ("{", "[]", "{}", '{"observations":[],"moves":[[0]],"x":0}',
                     '{"observations":[[true]],"moves":[[0]]}'):
            bad = run(text)
            self.assertEqual((bad.returncode, bad.stdout), (2, ""))
            self.assertTrue(bad.stderr)
            self.assertNotIn("Traceback", bad.stderr)

    # @spec:bridge
    def test_grid(self):
        pairs = list(map(list, itertools.product(range(2), repeat=2)))
        cases, costs = [], []
        for matrix in itertools.product(pairs, repeat=2):
            moves = list(matrix)
            for length in range(4):
                for trace in itertools.product(pairs, repeat=length):
                    rows = list(trace)
                    expected = exhaustive(rows, moves)
                    self.assertEqual(decode(rows, moves), expected, (moves, rows))
                    cases.append(" ".join(str(x) for row in moves + rows for x in row))
                    costs.append(expected[0])
        self.assertEqual(len(cases), 1360)
        result = subprocess.run([sys.executable, "../model.py", "decoder.dfy"],
                                input="\n".join(cases) + "\n", capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout[:500])
        self.assertEqual(list(map(int, result.stdout.split())), costs)
