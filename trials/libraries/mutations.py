"""Run each submitted unittest suite against a reference and six single faults."""
import sys
import types
import unittest

from check import API, bucket, clock, week


def reference(task, fault):
    def call(*args):
        for value in args:
            if type(value) is not int and not (fault == 'types' and isinstance(value, int)):
                raise TypeError
        if task == 'week':
            day, n = args
            if fault == 'zero' and n == 0 and day % 7 >= 5:
                return week(day, 1)
            if fault == 'backward' and n < 0:
                return week(day, -n)
            if fault == 'weekend' and day % 7 >= 5 and n:
                return week(week(day, 1 if n > 0 else -1), n)
            if fault == 'multiple' and n and n % 5 == 0:
                return day + n // 5 * 7
            if fault == 'precision' and abs(n) > 2**53:
                return week(day, int(float(n)))
            return week(day, n)
        if task == 'clock':
            a, x, b, y = args
            if not (0 <= a < 1440 and 0 <= b < 1440 and 0 <= x <= 1440 and 0 <= y <= 1440):
                raise ValueError
            if fault == 'empty' and (not x or not y):
                return x or y
            if fault == 'full':
                return clock(a, x % 1440, b, y % 1440)
            if fault == 'wrap':
                return max(0, min(a + x, b + y) - max(a, b))
            if fault == 'touch' and x and y and (a+x) % 1440 == b:
                return clock(*args) + 1
            if fault == 'pieces':
                return max(max(0, min(a+x, b+y+i) - max(a, b+i)) for i in (-1440, 0, 1440))
            return clock(*args)
        cap, p, t, r, dt, c = args
        if not (cap > 0 and p > 0 and c > 0 and 0 <= t <= cap and
                0 <= r < p and (t != cap or r == 0) and dt >= 0):
            raise ValueError
        ok, balance, rem = bucket(*args)
        if fault == 'prior':
            return bucket(cap, p, t, 0, dt, c)
        if fault == 'saturate' and t*p + r + dt >= cap*p:
            return ok, balance, (dt + r) % p
        if fault == 'reject' and not ok:
            return False, t, r
        if fault == 'exact' and ok and not balance:
            return False, c, rem
        if fault == 'oversize' and c > cap:
            raise ValueError
        return ok, balance, rem
    return call


FAULTS = dict(week='zero backward weekend multiple precision',
              clock='empty full wrap touch pieces',
              bucket='prior saturate reject exact oversize')


def run(task):
    results = {}
    for fault in ['reference', 'types', *FAULTS[task].split()]:
        sys.modules.pop('test_lib', None)
        module = sys.modules['lib'] = types.ModuleType('lib')
        setattr(module, API[task], reference(task, fault))
        suite = unittest.defaultTestLoader.loadTestsFromName('test_lib')
        result = unittest.TestResult()
        suite.run(result)
        results[fault] = [result.testsRun, len(result.failures), len(result.errors)]
    return results


if __name__ == '__main__':
    print(run(sys.argv[1]))
