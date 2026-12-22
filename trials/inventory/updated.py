class GildedRose:
    def __init__(self, items):
        self.items = items

    def update_quality(self):
        for item in self.items:
            name = item.name
            if name == "Sulfuras, Hand of Ragnaros":
                continue

            backstage = name == "Backstage passes to a TAFKAL80ETC concert"
            if backstage or name == "Aged Brie":
                if item.quality < 50:
                    item.quality += 1
                if backstage:
                    for threshold in (11, 6):
                        if item.sell_in < threshold and item.quality < 50:
                            item.quality += 1
                item.sell_in -= 1
                if item.sell_in < 0:
                    if backstage:
                        item.quality = item.quality - item.quality
                    elif item.quality < 50:
                        item.quality += 1
            else:
                decay = 2 if name == "Conjured" or name.startswith("Conjured ") else 1
                self._decay(item, decay)
                item.sell_in -= 1
                if item.sell_in < 0:
                    self._decay(item, decay)

    @staticmethod
    def _decay(item, amount):
        for _ in range(amount):
            if item.quality > 0:
                item.quality -= 1
