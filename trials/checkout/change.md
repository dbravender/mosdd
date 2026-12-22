# Change requests

1. Discount each complete product bundle by 10% of the combined normal price. Extra units remain at normal price. One toothbrush and one toothpaste make one example bundle.
2. Add an HTML receipt with the same data and number formatting as the plain receipt. Share the rendering logic where practical. Layout is free.

Exercise conventions: expose Teller.add_bundle(products) for distinct EACH products, one unit each, at least two products. Accept nonoverlapping bundles without other offers on their members. Use one negative discount per completed bundle type naming its members. Keep full precision until printing. Add ReceiptPrinter.print_html(receipt) returning HTML with escaped product and discount text in receipt order.

Existing API details needed for integration: Product has name and unit attributes and uses object identity. ProductQuantity has product and quantity. Import Discount(product, description, discount_amount) from model_objects and pass it to receipt.add_discount. Receipt.items and Receipt.discounts are ordered lists. Prices and quantities are numbers including floats. Preserve all existing public methods.
