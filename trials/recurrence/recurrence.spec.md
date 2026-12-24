# Monthly recurrence

Source: reference.go
Source: candidate.go
Source: ../model.py
Source: recurrence.dfy
Test: grid_test.go
Test: ../internal/grid/grid.go

In Go package `trial`, implement `func Candidate(year, month, day, interval, slots int, clamp bool, excluded []int) []int`. Assume years stay within 1–9999, month 1–12, day 1–31, positive interval and nonnegative slots.

- [months] Consider exactly slots months starting with the given year and month, advancing interval calendar months per slot. Skipped and excluded dates consume their slots.
- [day] Use the original requested day in each Gregorian month. If it exceeds the month's length, use the last day when clamp is true and skip the slot otherwise.
- [exclude] Encode each resulting date as 10000 × year + 100 × month + day. Omit any encoded value present in excluded, leaving that slice unchanged.
- [dates] Return the remaining encoded dates in chronological order, or nil if none.

## Invariants

- [shortDayClamp] For all valid inputs with day 1–28 and arbitrary exclusions, toggling clamp preserves the output sequence.
- [slotPartition] For all valid inputs and integers 0 < k < slots, the output equals the concatenation of the first k slots' result and a second run of slots − k slots starting k × interval calendar months after the original start, keeping the original day, interval, clamp and exclusions in both runs.
- [century] A single unclamped February 29 slot in a century year not divisible by 400 yields no date.
- [leapCentury] A single unexcluded February 29 slot in a year divisible by 400 returns that exact date.
