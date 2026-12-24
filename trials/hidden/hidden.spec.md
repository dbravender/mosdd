# Uniform hidden deals

Source: hidden.dfy
Source: sampler.py
Test: test_sampler.py

## Intent

Let a Trickster's Table AI sample possible Woodlanders deals without learning actual hidden locations. Give every legal assignment of distinct card IDs the same probability, conditional only on the unseen pool, bucket sizes and known suit voids. Order inside each bucket is immaterial.

## Requirements

- [pool] Accept distinct integer IDs 0–49, four nonnegative integer capacities summing to the pool size and three five-bit void masks. Reject invalid inputs. Sort IDs so equal ranks give identical deals regardless of hidden ownership or pool order. Callers exclude visible cards and the observer's hand.
- [voids] In ascending ID order assign each card to one of three opponents or the unrestricted talon. Suit is ID divided by ten, rounded down. Respect all five of each opponent's void bits, including bit 4 for cards 40–49, and fill every bucket exactly.
- [sampling] Count once per decision and reuse the prepared choices. Draw an unbiased integer below the exact count. Reject invalid ranks and impossible deals. The empty pool has one deal.
- [bias] For cards 0, 10, 20 with one slot per opponent and only the third void in suit 1, the four deals place card 0 with the opponents in proportions 1:1:2.

## Invariants

- [sound] Each in-range rank gives a legal assignment of every card, exhausting all capacities and respecting voids.
- [unique] Two in-range ranks producing the same assignment are equal.
- [complete] Every legal assignment has an in-range rank returning exactly that assignment.

For a fixed ordered pool, sound, unique and complete together establish the one-to-one mapping that sampling and bias rely on. The adapter validates and sorts the pool, obtains randomness and reconstructs buckets. Uniformity assumes a uniform rank source.
