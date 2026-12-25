"""Run from this directory with PYTHONPATH=starter python3 -B -m unittest -v test_change."""
import os
import unittest
from html.parser import HTMLParser
from itertools import product

from model_objects import Product, ProductUnit, SpecialOfferType
from receipt_printer import ReceiptPrinter as OriginalPrinter
from shopping_cart import ShoppingCart
from teller import Teller as OriginalTeller
from tests.fake_catalog import FakeCatalog

if os.environ.get("MOSDD_BASELINE"):
    Teller, ReceiptPrinter = OriginalTeller, OriginalPrinter
else:
    from updated.teller import Teller
    from updated.receipt_printer import ReceiptPrinter


class Visible(HTMLParser):
    def __init__(self):
        super().__init__()
        self.tags, self.text = [], []

    def handle_starttag(self, tag, attrs):
        self.tags.append(tag)

    def handle_data(self, data):
        self.text.append(data)


class Checkout(unittest.TestCase):
    def setUp(self):
        self.catalog = FakeCatalog()
        self.a = Product("Brush & <mint>", ProductUnit.EACH)
        self.b = Product("Paste", ProductUnit.EACH)
        self.c = Product("Floss", ProductUnit.EACH)
        self.fruit = Product("Pears", ProductUnit.KILO)
        for p, price in zip((self.a, self.b, self.c, self.fruit), (.99, 1.79, 1.25, 1.99)):
            self.catalog.add_product(p, price)

    # @spec:tel-init @spec:tel-offer @spec:tel-items @spec:tel-cart
    # @spec:prt-api @spec:prt-line @spec:prt-num @spec:prt-item @spec:prt-disc @spec:prt-total
    def test_legacy(self):
        for offer, count in product([None, *SpecialOfferType], range(12)):
            cart = ShoppingCart()
            for _ in range(count):
                cart.add_item(self.a)
            cart.add_item_quantity(self.fruit, 1.375)
            original, new = OriginalTeller(self.catalog), Teller(self.catalog)
            self.assertIs(new.catalog, self.catalog)
            self.assertEqual(new.offers, {})
            if offer:
                for shop in original, new:
                    shop.add_special_offer(offer, self.a, 7)
                    shop.add_special_offer(offer, self.a, 1.5)
            before = original.checks_out_articles_from(cart)
            after = new.checks_out_articles_from(cart)
            self.assertEqual(before.total_price(), after.total_price())
            for attr in ("items", "discounts"):
                self.assertEqual(list(map(vars, getattr(before, attr))), list(map(vars, getattr(after, attr))))
            for width in (8, 40, 60):
                self.assertEqual(OriginalPrinter(width).print_receipt(before),
                                 ReceiptPrinter(width).print_receipt(after))

    # @spec:bundle
    def test_bundles(self):
        for members in ((self.a, self.b), (self.a, self.b, self.c)):
            shop = Teller(self.catalog)
            shop.add_bundle(list(members))
            for counts in product(range(5), repeat=len(members)):
                cart = ShoppingCart()
                for p, n in zip(members, counts):
                    for _ in range(n):
                        cart.add_item(p)
                cart.add_item_quantity(self.fruit, 1.375)
                receipt = shop.checks_out_articles_from(cart)
                full = OriginalTeller(self.catalog).checks_out_articles_from(cart)
                saving = min(counts) * sum(self.catalog.unit_price(p) for p in members) / 10
                self.assertAlmostEqual(receipt.total_price(), full.total_price() - saving)
                self.assertEqual(len(receipt.discounts), int(saving > 0))
                if saving:
                    self.assertAlmostEqual(receipt.discounts[0].discount_amount, -saving)
                    label = ReceiptPrinter().print_discount(receipt.discounts[0])
                    for p in members:
                        self.assertIn(p.name, label)

    # @spec:html
    def test_html(self):
        for count in (0, 1, 3):
            cart = ShoppingCart()
            shop = OriginalTeller(self.catalog)
            if count:
                cart.add_item_quantity(self.a, count)
                cart.add_item_quantity(self.fruit, 1.375)
                shop.add_special_offer(SpecialOfferType.TEN_PERCENT_DISCOUNT, self.a, 10)
            receipt = shop.checks_out_articles_from(cart)
            parsed = Visible()
            parsed.feed(ReceiptPrinter().print_html(receipt))
            parsed.close()
            self.assertTrue(parsed.tags)
            self.assertNotIn("mint", parsed.tags)
            compact = lambda text: "".join(text.split())
            self.assertEqual(compact("".join(parsed.text)), compact(OriginalPrinter().print_receipt(receipt)))
