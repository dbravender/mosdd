"""Independent payment cases. Run only in an isolated process with the candidate."""
import itertools
import json
import random
import sys
from fractions import Fraction


class Int(int):
    pass


NAMES = 'weights minimums maximums excluded refund cash priority'.split()


def reference(cents, currency, count, weights=None, minimums=None, maximums=None,
              excluded=None, refund=None, cash=None, priority=None):
    vectors = weights, minimums, maximums, excluded, priority
    if type(currency) is not str or type(count) is not int or type(cents) is not int:
        raise TypeError
    if any(x is not None and type(x) is not int for x in (refund, cash)):
        raise TypeError
    for v in vectors:
        if v is not None and (type(v) is not tuple or any(type(x) is not int for x in v)):
            raise TypeError
    if count <= 0 or currency not in ('CAD', 'USD') or not 0 <= (refund or 0) <= cents:
        raise ValueError
    if cash not in (None, 0, 1) or any(v is not None and len(v) != count for v in vectors):
        raise ValueError
    order = priority or tuple(range(count))
    mask = excluded or (0,) * count
    weights = weights or (1,) * count
    minimums = minimums or (0,) * count
    if sorted(order) != list(range(count)) or set(mask) - {0, 1} or min(weights) <= 0:
        raise ValueError
    live = [i for i in order if not mask[i]]
    unit = 5 if cash and currency == 'CAD' else 1
    net = (cents - (refund or 0) + unit // 2) // unit
    if not live or min(minimums) < 0 or any(mask[i] and v for i, v in enumerate(minimums)):
        raise ValueError
    if any(x % unit for x in minimums + (maximums or ())):
        raise ValueError
    shares = [x // unit for x in minimums]
    caps = [x // unit for x in maximums] if maximums else [net] * count
    pool = net - sum(shares)
    if pool < 0 or any(x > y for x, y in zip(shares, caps)) or sum(caps[i] for i in live) < net:
        raise ValueError
    mass = sum(weights[i] for i in live)
    for i in live:
        shares[i] += int(Fraction(pool * weights[i], mass))
    for i in live[:net - sum(shares)]:
        shares[i] += 1
    # Move each donor's excess independently to the next available space.
    receivers = iter(live)
    j = next(receivers)
    for i in live:
        while shares[i] > caps[i]:
            while shares[j] >= caps[j]:
                j = next(receivers)
            moved = min(shares[i] - caps[i], caps[j] - shares[j])
            shares[i] -= moved
            shares[j] += moved
    assert sum(shares) == net
    return tuple(x * unit for x in shares)


def cases(stage):
    if stage == 1:
        for amount, cur, n in itertools.product([0, 1, 2, 5, 17, 100, 2**89 + 3], ['CAD', 'USD'], range(1, 9)):
            yield (amount, cur, n), {}
        for bad in [-1, True, 3.0, Int(2), None, '3']:
            yield (bad, 'CAD', 2), {}
            yield (3, 'USD', bad), {}
        for bad in [None, 'EUR', 1, 'cad']:
            yield (5, bad, 1), {}
        yield (-1, None, 0), {}
        yield (0, 'USD', 0), {}
        return
    if stage == 8:
        for n in (2048, 2051):
            amount = 10**50 + n
            yield (amount, 'CAD', n), dict(weights=tuple(i % 13 + 1 for i in range(n)),
                maximums=tuple(1 if i % 3 else amount for i in range(n)))
        return
    width = min(stage - 1, 7)
    if stage != 10:
        name = NAMES[width - 1]
        values = [True, 1.0, Int(1), '1', (), (1, 2, 3), (True, 1), (1, Int(1)), [1, 2], (-1, 2), (0, 0), (2, 1), (1, 1), -1, 2, 11, None]
        for value in values:
            yield (10, 'CAD', 2), {name: value}
        yield (-1, 'CAD', 2), {name: True}
    rng = random.Random(400 + stage)
    for k in range(144):
        n = rng.randrange(2, 7)
        cur = 'CAD' if k % 4 else 'USD'
        unit = 5 if width >= 6 and cur == 'CAD' and k % 3 else 1
        mask = tuple(int(i != k % n and rng.random() < .4) for i in range(n)) if width >= 4 else (0,) * n
        weights = tuple(rng.randrange(1, 15) for _ in range(n))
        mins = tuple(0 if m or width < 2 else unit * rng.randrange(6) for m in mask)
        refund = rng.randrange(16) if width >= 5 else 0
        gross = sum(mins) + refund + rng.randrange(80) + (10**40 if k % 17 == 0 else 0)
        caps = tuple(v + (gross * unit if i == k % n else unit * rng.randrange(15)) for i, v in enumerate(mins))
        opts = [weights, mins, caps, mask, refund, int(k % 3 != 0), tuple(rng.sample(range(n), n))][:width]
        if k % 5 == 1:
            opts[rng.randrange(width)] = None
        if k % 7 == 0:
            gross = k % 13
        args = (gross, cur, n)
        if k % 2:
            yield args + tuple(opts), {}
        else:
            yield args, dict(zip(NAMES, opts))
    if stage == 5:
        yield (4, 'USD', 2), dict(excluded=(1, 0), minimums=(1, 0))
        yield (4, 'USD', 2), dict(excluded=(1, 0), maximums=(7, 3))
    if stage == 7:
        for total in range(15):
            for opt in [{}, {'minimums': (1, 0)}, {'maximums': (5, 9)}, {'maximums': (5, 5)}]:
                yield (total, 'CAD', 2), dict(cash=1, **opt)


def outcome(fn, args, kwargs):
    try:
        value = fn(*args, **kwargs)
        if type(value) is not tuple or any(type(x) is not int for x in value):
            return 'wrong type'
        return value
    except Exception as err:
        return type(err).__name__


def score(fn, stage):
    failed = []
    first = None
    for i, (args, kwargs) in enumerate(cases(stage)):
        expected = outcome(reference, args, kwargs)
        assert isinstance(expected, tuple) or expected in ('TypeError', 'ValueError')
        actual = outcome(fn, args, kwargs)
        if expected != actual:
            failed.append(i)
            if first is None:
                first = [str(x)[:120] for x in (args, kwargs, expected, actual)]
    return [i + 1, failed, first]


if __name__ == '__main__':
    import payments
    for stage in range(1, int(sys.argv[1]) + 1):
        print(json.dumps(score(payments.allocate, stage)), flush=True)
