"""Checked Python entry point for the generated allocation code."""
from module_ import Currency_CAD, Currency_USD, Money_Money, default__


# @spec:types
def allocate(cents, currency, count):
    if type(cents) is not int or type(count) is not int:
        raise TypeError("cents and count must be integers")
    if type(currency) not in (Currency_CAD, Currency_USD):
        raise TypeError("expected a CAD or USD currency value")
    return default__.Allocate(Money_Money(cents, currency), count)
