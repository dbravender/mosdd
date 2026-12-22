from math import floor

from model_objects import Discount, Offer, ProductUnit
from receipt import Receipt


class Teller:
    def __init__(self, catalog):
        self.catalog = catalog
        self.offers = {}
        self._bundles = []
        self._members = set()

    def add_special_offer(self, offer_type, product, argument):
        if product in self._members:
            raise ValueError("Bundle products cannot have other offers")
        self.offers[product] = Offer(offer_type, product, argument)

    def add_bundle(self, products):
        products = tuple(products)
        if len(products) < 2 or len(set(products)) != len(products):
            raise ValueError("A bundle needs at least two distinct products")
        for product in products:
            if product.unit != ProductUnit.EACH:
                raise ValueError("Only EACH products can be bundled")
            if product in self._members or product in self.offers:
                raise ValueError("Bundle products cannot have other offers")
        self._bundles.append(products)
        self._members.update(products)

    def checks_out_articles_from(self, the_cart):
        receipt = Receipt()
        quantities = {}
        prices = {}
        for item in the_cart.items:
            product, quantity = item.product, item.quantity
            unit_price = self.catalog.unit_price(product)
            receipt.add_product(product, quantity, unit_price, quantity * unit_price)
            if product in self._members:
                quantities[product] = quantities.get(product, 0) + quantity
                prices[product] = unit_price

        the_cart.handle_offers(receipt, self.offers, self.catalog)
        for bundle in self._bundles:
            count = floor(min(quantities.get(product, 0) for product in bundle))
            if count > 0:
                price = sum(prices[product] for product in bundle)
                names = " + ".join(product.name for product in bundle)
                receipt.add_discount(Discount(bundle[0], f"10% bundle: {names}", -count * price / 10))
        return receipt
