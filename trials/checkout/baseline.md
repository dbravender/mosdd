# teller.py

- [tel-init] Import `Offer` from `model_objects` and `Receipt` from `receipt`. `Teller(catalog)` stores the same object as `self.catalog` and creates a fresh empty dict `self.offers`.
- [tel-offer] `add_special_offer(self, offer_type, product, argument)` assigns `Offer(offer_type, product, argument)` to `self.offers[product]`, replacing any previous entry for that key, and returns `None`.
- [tel-items] `checks_out_articles_from(self, the_cart)` creates a fresh `Receipt()`. For each entry in `the_cart.items` in order, including repeats, use its `product` and `quantity`, fetch `unit_price = self.catalog.unit_price(product)` once and call `receipt.add_product(product, quantity, unit_price, quantity * unit_price)` without rounding.
- [tel-cart] After all entries, even for an empty cart or no offers, call `the_cart.handle_offers(receipt, self.offers, self.catalog)` once and return that receipt. Offers persist across checkouts.

# receipt_printer.py

- [prt-api] Import `ProductUnit` from `model_objects`. `ReceiptPrinter(columns=40)` stores `self.columns = columns`. `print_receipt(self, receipt)` returns a string concatenating `self.print_receipt_item(item)` for each of `receipt.items`, then `self.print_discount(discount)` for each of `receipt.discounts` in order, then one literal `"\n"` even if empty, then `self.present_total(receipt)`.
- [prt-line] `format_line_with_whitespace(self, name, value)` returns name, exactly `max(0, self.columns - len(name) - len(value))` ASCII spaces, value and `"\n"`. Preserve both strings in full even when they touch or exceed the width.
- [prt-num] `print_price(self, price)` returns `"%.2f" % price`. `print_quantity(self, item)` returns `str(item.quantity)` if `ProductUnit.EACH == item.product.unit`, otherwise `"%.3f" % item.quantity`.
- [prt-item] `print_receipt_item(self, item)` returns `self.format_line_with_whitespace(item.product.name, self.print_price(item.total_price))`. Only when `item.quantity != 1`, append the unpadded line `f"  {self.print_price(item.price)} * {self.print_quantity(item)}\n"` with two leading spaces.
- [prt-disc] `print_discount(self, discount)` returns `self.format_line_with_whitespace(f"{discount.description} ({discount.product.name})", self.print_price(discount.discount_amount))`, preserving the amount's sign.
- [prt-total] `present_total(self, receipt)` returns `self.format_line_with_whitespace("Total: ", self.print_price(receipt.total_price()))`. The label includes one trailing space.
