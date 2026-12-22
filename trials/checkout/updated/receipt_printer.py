from html import escape

from model_objects import ProductUnit


class ReceiptPrinter:
    def __init__(self, columns=40):
        self.columns = columns

    def print_receipt(self, receipt):
        lines = [self.print_receipt_item(item) for item in receipt.items]
        lines.extend(self.print_discount(discount) for discount in receipt.discounts)
        return "".join(lines) + "\n" + self.present_total(receipt)

    def print_html(self, receipt):
        return f"<pre>{escape(self.print_receipt(receipt))}</pre>"

    def format_line_with_whitespace(self, name, value):
        spaces = " " * max(0, self.columns - len(name) - len(value))
        return f"{name}{spaces}{value}\n"

    def print_price(self, price):
        return "%.2f" % price

    def print_quantity(self, item):
        if ProductUnit.EACH == item.product.unit:
            return str(item.quantity)
        return "%.3f" % item.quantity

    def print_receipt_item(self, item):
        line = self.format_line_with_whitespace(item.product.name, self.print_price(item.total_price))
        if item.quantity != 1:
            line += f"  {self.print_price(item.price)} * {self.print_quantity(item)}\n"
        return line

    def print_discount(self, discount):
        return self.format_line_with_whitespace(
            f"{discount.description} ({discount.product.name})",
            self.print_price(discount.discount_amount),
        )

    def present_total(self, receipt):
        return self.format_line_with_whitespace("Total: ", self.print_price(receipt.total_price()))
