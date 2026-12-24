"""Apply one requirement change incorrectly to a known-good API."""
import sys
import types
import unittest

from check import API, bucket, clock, week

FAULTS = {'week': 'on_start weekend landing backwards',
          'clock': 'empty cap second wrap',
          'bucket': 'exact debit reject carry'}


def api(task, bug):
    def validate(*values):
        for x in values:
            if type(x) is not int and not (bug == 'types' and isinstance(x, int)):
                raise TypeError

    def shift(day, count, holiday=None):
        validate(day, count)
        if holiday is not None:
            validate(holiday)
        result = week(day, count)
        if holiday is None or count == 0 or bug == 'ignore':
            return result
        crossed = day < holiday <= result if count > 0 else result <= holiday < day
        if bug == 'on_start' and holiday == day:
            crossed = True
        if bug == 'landing' and holiday == result or bug == 'backwards' and count < 0:
            return result
        if crossed and (holiday % 7 < 5 or bug == 'weekend'):
            return week(result, 1 if count > 0 else -1)
        return result

    def overlap(a, length_a, b, length_b, cleanup=0):
        validate(a, length_a, b, length_b, cleanup)
        if not (0 <= a < 1440 and 0 <= b < 1440 and 0 <= length_a <= 1440
                and 0 <= length_b <= 1440 and 0 <= cleanup <= 1440):
            raise ValueError
        size = length_a
        if (size or bug == 'empty') and bug != 'ignore':
            size += cleanup
            if size > 1440 and bug == 'cap':
                raise ValueError
            size = min(1440, size)
            if bug == 'wrap' and cleanup:
                size = min(size, 1440-a)
        if bug == 'second' and length_b:
            length_b = min(1440, length_b + cleanup)
        return clock(a, size, b, length_b)

    def admit(capacity, period, tokens, carry, elapsed, cost, reserve=0):
        validate(capacity, period, tokens, carry, elapsed, cost, reserve)
        if not (0 <= reserve <= capacity and capacity > 0 and period > 0 and
                0 <= tokens <= capacity and 0 <= carry < period and
                (tokens < capacity or carry == 0) and elapsed >= 0 and cost > 0):
            raise ValueError
        if bug == 'ignore':
            reserve = 0
        need = cost + reserve
        if bug == 'exact' and reserve:
            need += 1
        ok, left, rem = bucket(capacity, period, tokens, carry, elapsed, need)
        if ok and bug != 'debit':
            left += need - cost
        if not ok and reserve and bug == 'reject':
            return False, tokens, carry
        if reserve and bug == 'carry':
            rem = 0
        return ok, left, rem

    return dict(week=shift, clock=overlap, bucket=admit)[task]


def run(task):
    results = {}
    for fault in ['reference', 'ignore', 'types', *FAULTS[task].split()]:
        sys.modules.pop('test_lib', None)
        module = sys.modules['lib'] = types.ModuleType('lib')
        setattr(module, API[task], api(task, fault))
        suite = unittest.defaultTestLoader.loadTestsFromName('test_lib')
        result = unittest.TestResult()
        suite.run(result)
        results[fault] = [result.testsRun, len(result.failures), len(result.errors)]
    return results


if __name__ == '__main__':
    print(run(sys.argv[1]))
