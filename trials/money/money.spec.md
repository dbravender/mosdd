# Exact payment allocation

Source: money.dfy
Source: payments.py
Test: money.dfy
Test: test_money.py

## Intent

Split a CAD or USD payment equally among an ordered group without losing a cent. Give leftover cents to the earliest recipients so retries produce the same result.

## Requirements

- [types] Python callers use payments.allocate(cents, currency, count). Raise TypeError unless cents and count are exact integers and currency is a generated CAD or USD value. Reject booleans and floats without coercion.
- [invalid] Return Invalid for negative cents or a nonpositive recipient count.
- [examples] Split 100 cents three ways as 34, 33, 33 and 102 cents four ways as 26, 26, 25, 25. Allow zero shares and amounts above 64 bits.

## Invariants

- [conserved] Every nonnegative payment to a positive number of recipients succeeds. The shares sum to the original cents.
- [ordered] Return one share per recipient in the original currency. Each share gets the integer quotient plus one cent for indices below the remainder.
- [fair] Each share is nonnegative. No two shares differ by more than one cent.
