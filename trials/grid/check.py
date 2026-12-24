"""Independent oracle for the integer grid trial. Put the submission on PYTHONPATH."""
from grid import snap


class Int(int):
    pass


def cases():
    for origin in [-7, 0, 3, 10**100 + 1]:
        for step in range(1, 13):
            for k in range(-5, 6):
                for remainder in range(step):
                    value = origin + k * step + remainder
                    # Compare adjacent points by distance, then by index parity.
                    def score(i):
                        return abs(origin + i * step - value), i % 2
                    yield (value, step, origin), min((k, k + 1), key=score) * step + origin
    yield (-(10**120 + 1), 2), -10**120
    yield (5, 2), 4
    yield (10**200, 10**201), 0
    for bad in (False, True, 1.0, None, '1', Int(2)):
        for args in [(bad, 1), (1, bad), (1, 1, bad), (bad, 0), (1, -1, bad)]:
            yield args, TypeError
    yield (1, 0), ValueError
    yield (1, -2), ValueError


failures = []
for total, (args, expected) in enumerate(cases(), 1):
    try:
        result = snap(*args)
        if type(result) is not int or result != expected:
            failures.append(args)
    except Exception as error:
        if type(error) is not expected:
            failures.append(args)
print(f"{total - len(failures)}/{total} passed")
if failures:
    raise SystemExit(f"First failures: {failures[:2]}")
