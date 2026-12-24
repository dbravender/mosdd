"""Check the study oracle against a unit-at-a-time allocation."""
import unittest

from oracle import cases, outcome, reference


class Oracle(unittest.TestCase):
    def test_known_answers(self):
        self.assertEqual(reference(10, 'CAD', 3, (1, 2, 3)), (2, 3, 5))
        self.assertEqual(reference(12, 'USD', 3, maximums=(2, 10, 8)), (2, 6, 4))
        self.assertEqual(reference(20, 'CAD', 2, refund=7, cash=1), (10, 5))
        self.assertEqual(reference(12, 'USD', 3, maximums=(2, 10, 8), priority=(2, 1, 0)), (2, 4, 6))
        self.assertEqual(reference(2**63, 'USD', 2), (2**62, 2**62))
        self.assertRaises(TypeError, reference, -1, 'USD', 2, (True, 1))
        self.assertRaises(ValueError, reference, 4, 'USD', 2, excluded=(1, 0), maximums=(7, 3))

    def test_small_allocations(self):
        checked = 0
        for stage in range(1, 11):
            for args, kw in cases(stage):
                result = outcome(reference, args, kw)
                self.assertTrue(isinstance(result, tuple) or result in ('ValueError', 'TypeError'))
                if isinstance(result, tuple) and args[0] < 200:
                    self.assertEqual(result, slow(*args, **kw))
                    checked += 1
        self.assertGreater(checked, 600)


def slow(cents, currency, count, weights=None, minimums=None, maximums=None,
         excluded=None, refund=None, cash=None, priority=None):
    """Only called on valid, small amounts."""
    unit = 5 if cash and currency == 'CAD' else 1
    net = round((cents - (refund or 0)) / unit)
    live = [i for i in priority or range(count) if not excluded or not excluded[i]]
    weights = weights or [1] * count
    out = [x // unit for x in minimums] if minimums else [0] * count
    remaining = net - sum(out)
    total_weight = sum(weights[i] for i in live)
    for i in live:
        quota = 0
        while (quota + 1) * total_weight <= remaining * weights[i]:
            quota += 1
        out[i] += quota
    for i in live:
        if sum(out) == net:
            break
        out[i] += 1
    if maximums:
        for i in live:
            out[i] = min(out[i], maximums[i] // unit)
        while sum(out) < net:
            i = next(j for j in live if out[j] * unit < maximums[j])
            out[i] += 1
    return tuple(unit * x for x in out)
