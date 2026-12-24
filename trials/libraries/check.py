"""Held-out API checks. Run with the submission on PYTHONPATH."""
import itertools
import random
import sys

BIG = 10**80


class Int(int):
    pass


def week(day, count):
    # After one working day, each complete work week is exactly seven days.
    direction = -1 if count < 0 else 1
    left = abs(count)
    while left:
        day += direction
        if day % 7 < 5:
            left -= 1
            weeks, left = divmod(left, 5)
            day += direction * 7 * weeks
    return day


def clock(a, length_a, b, length_b):
    def covered(start, length):
        return {(start + i) % 1440 for i in range(length)}
    return len(covered(a, length_a) & covered(b, length_b))


def bucket(capacity, period, tokens, carry, elapsed, cost):
    # Count available time in sub-token units, saturating before withdrawal.
    units = min(capacity * period, period * tokens + elapsed + carry)
    allowed = units >= period * cost
    return (allowed, *divmod(units - int(allowed) * period * cost, period))


API = dict(week='shift', clock='overlap', bucket='admit')
VALID = dict(week=(0, 1), clock=(0, 1, 0, 1), bucket=(3, 2, 1, 0, 1, 1))


def cases(task):
    good = VALID[task]
    for i in range(len(good)):
        for bad in [False, True, 1.0, None, '1', Int(1)]:
            yield good[:i] + (bad,) + good[i+1:], TypeError
    if task == 'week':
        days = list(range(-21, 22)) + [-BIG, BIG]
        counts = list(range(-35, 36)) + [-BIG, BIG, BIG + 5, -BIG - 1]
        for args in itertools.product(days, counts):
            yield args, week(*args)
    elif task == 'clock':
        for i, high in enumerate((1439, 1440, 1439, 1440)):
            for bad in (-1, high + 1, BIG):
                yield good[:i] + (bad,) + good[i+1:], ValueError
        yield (-1, 0, 1, True), TypeError
        starts = [0, 1, 719, 720, 1438, 1439]
        lengths = [0, 1, 2, 719, 720, 721, 1439, 1440]
        for args in itertools.product(starts, lengths, starts, lengths):
            yield args, clock(*args)
        rng = random.Random(809)
        for _ in range(500):
            args = tuple(rng.randrange(bound) for bound in (1440, 1441, 1440, 1441))
            yield args, clock(*args)
    else:
        for i, values in enumerate([(0, -1), (0, -1), (-1, 4), (-1, 2), (-1,), (0, -1)]):
            for bad in values:
                yield good[:i] + (bad,) + good[i+1:], ValueError
        yield (3, 2, 3, 1, 1, 1), ValueError
        yield (0, 1, 0, 0, 0, False), TypeError
        for cap, period in itertools.product(range(1, 6), range(1, 5)):
            for tokens in range(cap + 1):
                for carry in range(period if tokens < cap else 1):
                    for elapsed, cost in itertools.product(range(13), range(1, cap+3)):
                        args = cap, period, tokens, carry, elapsed, cost
                        yield args, bucket(*args)
        for args in [(BIG, BIG, BIG-2, BIG-1, BIG+3, BIG),
                     (BIG, 5, 1, 3, BIG, BIG), (1, 3, 0, 1, BIG, 2)]:
            yield args, bucket(*args)


def matches(actual, expected):
    if type(actual) is not type(expected):
        return False
    if isinstance(expected, tuple) and tuple(map(type, actual)) != (bool, int, int):
        return False
    return actual == expected


def score(task, fn):
    failures = 0
    for n, (args, expected) in enumerate(cases(task), 1):
        try:
            result = fn(*args)
            correct = matches(result, expected)
        except Exception as error:
            result = type(error)
            correct = result is expected
        if not correct:
            if failures < 2:
                print(args, 'expected', expected, 'got', result)
            failures += 1
    print(n - failures, '/', n)
    return failures


if __name__ == '__main__':
    import lib
    task_name = sys.argv[1]
    sys.exit(int(bool(score(task_name, getattr(lib, API[task_name])))))
