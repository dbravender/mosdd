# Supermarket checkout
Source: starter/catalog.py
Source: starter/model_objects.py
Source: starter/shopping_cart.py
Source: starter/receipt.py
Source: starter/teller.py
Source: starter/receipt_printer.py
Source: updated/teller.py
Source: updated/receipt_printer.py
Source: ../model.py
Source: checkout.dfy
Test: starter/tests/fake_catalog.py
Test: starter/tests/test_supermarket.py
Test: test_change.py
Test: ../compare_python.py

- [tel-init] Teller(catalog) retains the catalog and starts with empty offers.
- [tel-offer] add_special_offer(type, product, argument) replaces that product's offer.
- [tel-items] checks_out_articles_from(cart) creates one receipt row per entry in order, including repeats, at quantity times catalog price.
- [tel-cart] Apply the cart's offer rules after adding all entries. Return a fresh receipt and retain offers across checkouts.
- [bundle] add_bundle(products) groups at least two distinct EACH products, one unit each. Groups are disjoint and members have only the bundle offer. For each group with complete sets, list one negative discount naming all members for 10% of their combined normal price times the number of sets. Charge extras at full price.
- [prt-api] ReceiptPrinter(columns=40).print_receipt(receipt) prints items, discounts, a blank line and the total.
- [prt-line] Pad between label and value with spaces to the requested width, keeping both in full. End each line with a newline.
- [prt-num] Format prices with two decimal places, EACH quantities as supplied and weights with three decimal places.
- [prt-item] Print name and line total. For quantities other than one append a line with two leading spaces and `unit price * quantity`.
- [prt-disc] Print `description (product name)` and signed discount amount.
- [prt-total] Print `Total: ` and the receipt total. Round only for display.
- [html] print_html(receipt) preserves text receipt data, order and number formatting with HTML escaping.

## Invariants

- [addCompleteSets] For a valid bundle of at least two distinct EACH products with nonnegative integer cart totals (counting missing products as zero), adding k units of every member increases the number of complete bundles by exactly k for any nonnegative integer k.
- [completeCount] The complete set count fits every member total and equals at least one member total.
