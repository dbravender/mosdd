# Daily inventory update
Source: starter/gilded_rose.py
Source: updated.py
Source: ../model.py
Source: inventory.dfy
Test: test_change.py
Test: ../compare_python.py

- [inv-api] GildedRose(items).update_quality() mutates each Item in place, in order, preserves names and collection identity and returns None.
- [inv-day] Decrement sell_in daily. Expired rates apply when the day starts at sell_in ≤ 0. Gains stop at 50 and losses at zero.
- [inv-normal] Ordinary items lose 1 quality per day, 2 when expired.
- [conjured] Names equal to `Conjured` or starting with `Conjured ` lose 2 quality per day, 4 when expired. Match case exactly.
- [inv-brie] Aged Brie gains 1 quality per day, 2 when expired.
- [inv-pass] Backstage passes to a TAFKAL80ETC concert gain 1 above 10 days, 2 at 6–10 and 3 at 1–5. Expired passes drop to zero.
- [inv-sulf] Sulfuras, Hand of Ragnaros keeps both sell_in and quality unchanged.

## Invariants

- [doubleStartingQuality] For any nonnegative integer q and integer sell_in s, if an ordinary item starts at quality q and a Conjured item at quality 2q, both with sell_in s, then after one update of each the Conjured item's quality is exactly twice the ordinary item's remaining quality.
- [dailyDecay] Ordinary and Conjured quality decreases by the specified daily rate, doubled on expiry and clipped at zero.
