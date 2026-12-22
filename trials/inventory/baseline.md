# gilded_rose.py

- [inv-api] `GildedRose(items)` stores the original collection as `self.items`. Each `update_quality(self)` iterates it in order, mutating each supplied `Item` once per occurrence, and returns `None`. Names match exactly and remain unchanged.
- [inv-day] Apply the first quality change using the original `sell_in`, then subtract one from `sell_in` except for Sulfuras. Apply expired effects only when the resulting `sell_in < 0`. Check each individual increase of one against `quality < 50` and each decrease of one against `quality > 0`. Do not otherwise clamp values.
- [inv-normal] Every other name outside the three exceptions below loses one quality, then loses one more if expired.
- [inv-brie] `Aged Brie` gains one quality, then gains one more if expired.
- [inv-pass] `Backstage passes to a TAFKAL80ETC concert` gains one quality, plus one if the original `sell_in < 11` and another if it was below 6. If expired, replace quality with `quality - quality` regardless of the previous value.
- [inv-sulf] `Sulfuras, Hand of Ragnaros` keeps both quality and sell_in unchanged even when expired.
