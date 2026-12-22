# Monthly recurrence

Source: reference.go
Source: candidate.go
Test: grid_test.go

In Go package `trial`, implement `func Candidate(year, month, day, interval, slots int, clamp bool, excluded []int) []int`. Assume years stay within 1–9999, month 1–12, day 1–31, positive interval and nonnegative slots.

- [months] Consider exactly slots months starting with the given year and month, advancing interval calendar months per slot. Skipped and excluded dates consume their slots.
- [day] Use the original requested day in each Gregorian month. If it exceeds the month's length, use the last day when clamp is true and skip the slot otherwise.
- [exclude] Encode each resulting date as 10000 × year + 100 × month + day. Omit any encoded value present in excluded, leaving that slice unchanged.
- [dates] Return the remaining encoded dates in chronological order, or nil if none.
