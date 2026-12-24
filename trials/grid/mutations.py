"""Run a submitted unittest suite against a reference and six single defects."""
import sys
import types
import unittest

def snap(value, step, origin=0):
    args = value, step, origin
    if fault == "precedence" and type(step) is int and step <= 0:
        raise ValueError
    if not all(type(x) is int or (fault == "subclass" and isinstance(x, int)) for x in args):
        raise TypeError
    if step <= 0:
        raise ValueError
    if fault == "origin":
        origin = 0
    q, r = divmod(value - origin, step)
    if fault == "precision" and abs(value) > 2**53:
        return origin + round((value - origin) / step) * step
    odd = q % 2
    if fault == "ties":
        odd = 1
    if fault == "negative" and q < 0:
        odd = 0
    return origin + step * (q + int(2 * r > step or (2 * r == step and odd)))

sys.modules["grid"] = types.ModuleType("grid")
sys.modules["grid"].snap = snap
for fault in ["reference", "precedence", "subclass", "origin", "precision", "ties", "negative"]:
    suite = unittest.defaultTestLoader.loadTestsFromName("test_grid")
    result = unittest.TestResult()
    suite.run(result)
    print(fault, result.testsRun, len(result.failures), len(result.errors))
