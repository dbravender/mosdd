"""Compare the two Lean projections with observable first-submission behavior."""
from itertools import product
from pathlib import Path
from subprocess import PIPE, run
from unittest import TestCase

from checkout.test_change import Checkout, ShoppingCart, Teller
from inventory.updated import GildedRose
from inventory.starter.gilded_rose import Item


def evaluate(trial, expression):
    source = Path(trial, trial + ".lean").read_text()
    result = run(["lean", "--stdin"], input=source + "\n#eval " + expression + "\n",
                 text=True, stdout=PIPE, check=True)
    return list(map(int, result.stdout.split()))


class Translations(TestCase):
    def test_quality(self):
        items = [Item(name, day, q) for day, q, name in
                 product(range(-2, 13), range(51), ("Bread", "Conjured"))]
        GildedRose(items).update_quality()
        values = evaluate("inventory", """show IO Unit from do
  for i in [:15] do
    for q in [:51] do
      for c in [false, true] do
        IO.println (run (Int.ofNat i - 2) q c)""")
        self.assertEqual(values, [item.quality for item in items])

    def test_sets(self):
        fixture = Checkout()
        fixture.setUp()
        for size in (2, 3):
            members = (fixture.a, fixture.b, fixture.c)[:size]
            shop = Teller(fixture.catalog)
            shop.add_bundle(members)
            price = sum(fixture.catalog.unit_price(p) for p in members)
            cases = list(product(range(5), repeat=size))
            rows = [list(row) for row in cases]
            values = evaluate("checkout", f"List.forM {rows} fun row => IO.println (run row)")
            self.assertEqual(len(values), len(cases))
            for counts, sets in zip(cases, values):
                cart = ShoppingCart()
                for p, n in zip(members, counts):
                    if n:
                        cart.add_item_quantity(p, n)
                discounts = shop.checks_out_articles_from(cart).discounts
                self.assertAlmostEqual(-sum(d.discount_amount for d in discounts), sets * price / 10)
