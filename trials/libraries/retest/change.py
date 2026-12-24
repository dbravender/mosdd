"""Hidden maintenance cases, including positional and keyword calls."""
import sys

from check import API, BIG, Int, VALID, clock, matches, week

PARAM = dict(week='holiday', clock='cleanup', bucket='reserve')


def calendar(d, n, holiday):
    if abs(n) > 100:
        # Only use the closed form for the known large case below.
        assert d == 0 and holiday == 1 and n == BIG
        return BIG // 5 * 7 + 1
    delta = -1 if n < 0 else 1
    while n:
        d += delta
        if d % 7 < 5 and d != holiday:
            n -= delta
    return d


def changed(task):
    for v in (True, False, Int(1), 1.0, '1'):
        yield VALID[task], v, TypeError
    if task == 'week':
        for d in range(-8, 9):
            for n in range(-10, 11):
                for h in [None, *range(-10, 11), week(d, n)]:
                    yield (d, n), h, calendar(d, n, h)
        yield (0, BIG), 1, calendar(0, BIG, 1)
    elif task == 'clock':
        yield (-1, 1, 1, 1), True, TypeError
        for bad in (None, -1, 1441, BIG):
            yield VALID[task], bad, TypeError if bad is None else ValueError
        for a in (0, 721, 1439):
            for x in (0, 1, 30, 720, 1439, 1440):
                for b in (0, 2, 700, 1439):
                    for y in (0, 1, 400, 1440):
                        for extra in (0, 1, 31, 720, 1440):
                            yield (a, x, b, y), extra, clock(a, x + extra if x else 0, b, y)
    else:
        yield (0, 2, 0, 0, 1, 1), 1.5, TypeError
        for bad in (None, -1, 4, BIG):
            yield VALID[task], bad, TypeError if bad is None else ValueError
        for cap in range(1, 6):
            for t in range(cap + 1):
                for c in range(1, cap + 2):
                    for hold in range(cap + 1):
                        for r in range(3 if t < cap else 1):
                            for dt in (0, 1, 4, 9, BIG):
                                units = min(cap * 3, t*3 + r + dt)
                                ok = units >= (c + hold)*3
                                yield (cap, 3, t, r, dt, c), hold, (ok, units//3 - ok*c, units%3)
        yield (BIG, 1, BIG, 0, 0, 1), BIG, (False, BIG, 0)


def score_change(task, fn):
    failures = total = 0
    for args, extra, expected in changed(task):
        for by_name in (False, True):
            total += 1
            try:
                result = fn(*args, **{PARAM[task]: extra}) if by_name else fn(*args, extra)
                ok = matches(result, expected)
            except Exception as e:
                result = type(e)
                ok = result is expected
            if not ok:
                if failures < 2:
                    print(args, extra, by_name, 'expected', expected, 'got', result)
                failures += 1
    print(total - failures, '/', total)
    return failures


if __name__ == '__main__':
    import lib
    task = sys.argv[1]
    sys.exit(int(bool(score_change(task, getattr(lib, API[task])))))
