"""Run from this directory with python3 -B -m unittest -v test_change."""
import os
import unittest
from itertools import product

from starter.gilded_rose import GildedRose as Original, Item

if os.environ.get("MOSDD_BASELINE"):
    GildedRose = Original
else:
    from updated import GildedRose


class Inventory(unittest.TestCase):
    def compare(self, names, changed):
        cases = product(names, range(-2, 13), range(51))
        items = [Item(*args) for args in cases]
        expected = [Item(i.name, i.sell_in, i.quality) for i in items]
        refs = tuple(items)
        shop = GildedRose(items)
        errors = 0
        for _ in range(3):
            if changed:
                for item in expected:
                    loss = 4 if item.sell_in <= 0 else 2
                    item.quality = max(0, item.quality - loss)
                    item.sell_in -= 1
            else:
                Original(expected).update_quality()
            self.assertIsNone(shop.update_quality())
            self.assertIs(shop.items, items)
            self.assertEqual(tuple(items), refs)
            errors += sum(vars(i) != vars(j) for i, j in zip(items, expected))
        self.assertEqual(errors, 0, f"{errors} mismatches across {len(items)*3} transitions")

    # @spec:inv-api @spec:inv-day @spec:inv-normal @spec:inv-brie @spec:inv-pass @spec:inv-sulf
    def test_legacy(self):
        self.compare(["Bread", "Aged Brie", "Backstage passes to a TAFKAL80ETC concert",
                      "Sulfuras, Hand of Ragnaros", "Conjuredly", "conjured pie"], False)
        relic = Item("Sulfuras, Hand of Ragnaros", -1, 80)
        GildedRose([relic]).update_quality()
        self.assertEqual((relic.sell_in, relic.quality), (-1, 80))

    # @spec:conjured
    def test_conjured(self):
        self.compare(["Conjured", "Conjured Mana Cake"], True)
