"""Exercise the Python API generated from money.dfy."""
import unittest

from module_ import Currency_CAD as CAD, Currency_USD as USD, Money_Money as Money
from payments import allocate


class PaymentAllocation(unittest.TestCase):
    # @spec:examples @spec:ordered
    def test_extra_cents_go_to_first_recipients(self):
        result = allocate(102, CAD(), 4)
        self.assertEqual(list(result.shares), [
            Money(26, CAD()), Money(26, CAD()), Money(25, CAD()), Money(25, CAD()),
        ])

    # @spec:examples @spec:conserved @spec:fair
    def test_exact_shares(self):
        for cents, count, expected in [
            (100, 3, [34, 33, 33]),
            (120, 3, [40, 40, 40]),
            (2, 4, [1, 1, 0, 0]),
            (0, 2, [0, 0]),
            (2**64 + 1, 2, [2**63 + 1, 2**63]),
        ]:
            with self.subTest(cents=cents, count=count):
                result = allocate(cents, USD(), count)
                self.assertEqual(list(result.shares), [Money(n, USD()) for n in expected])

    # @spec:types
    def test_rejects_non_integer_amounts_counts_and_unknown_currency(self):
        for args in [(5.5, CAD(), 2), (5.0, CAD(), 2), (True, USD(), 1),
                     (5, USD(), True), (5, CAD(), 2.0), (5, "CAD", 2), (5, None, 2)]:
            with self.subTest(args=args), self.assertRaises(TypeError):
                allocate(*args)

    # @spec:invalid
    def test_invalid_payment_or_recipient_count(self):
        for cents, count in [(-1, 2), (100, 0), (100, -1)]:
            with self.subTest(cents=cents, count=count):
                self.assertTrue(allocate(cents, CAD(), count).is_Invalid)
