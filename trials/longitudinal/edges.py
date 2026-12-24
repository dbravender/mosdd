"""Supplementary sweep designed after reviewing early results."""
from oracle import NAMES, Int, score
import random


def edge_cases(stage):
    rng = random.Random(911 + stage)
    if stage == 1:
        for n in (1, 2, 5, 11, 40):
            for value in (0, n-1, n, 2*n-1, 2**63, 10**100):
                yield (), dict(cents=value, count=n, currency='CAD')
        return
    if stage == 8:
        yield (10**60, 'CAD', 2048), {'maximums': (10**60,) * 2048, 'cash': 1}
        return
    width = min(7, stage-1)
    if stage == 7:
        for amount in range(1, 19):
            yield (amount, 'CAD', 2), dict(cash=1, maximums=(amount, amount))
    for k in range(300):
        n = rng.choice((1, 2, 3, 4))
        c = rng.choice((0, 1, 3, 7, 11, 19, 23, 2**64, 2**64+1))
        options = [
            tuple(rng.choice((1, 2, 10**22)) for _ in range(n)),
            tuple(rng.choice((0, 0, 1, 5)) for _ in range(n)),
            tuple(rng.choice((0, 1, c, c*2, 10)) for _ in range(n)),
            tuple(rng.choice((0, 0, 1)) for _ in range(n)),
            rng.choice((0, 1, c, c//2)),
            rng.choice((0, 1, 1)),
            tuple(rng.sample(range(n), n))][:width]
        kwargs = {name: val for name, val in zip(NAMES, options)
                  if name == NAMES[width-1] or rng.random() < .5}
        yield (c, 'CAD' if k%3 else 'USD', n), kwargs
    for value in (True, Int(0), 0.0, '0'):
        for args in [(-1, 'CAD', 1), (10, 'EUR', 1), (1, 'USD', 0)]:
            yield args, {NAMES[width-1]: value if width in (5, 6) else (value,)}


if __name__ == '__main__':
    import json
    import oracle
    import payments
    import sys
    oracle.cases = edge_cases
    for group in range(1, int(sys.argv[1]) + 1):
        print(json.dumps(score(payments.allocate, group)), flush=True)
