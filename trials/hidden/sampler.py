"""Woodlanders adapter. Supply only unseen cards and public constraints."""
from secrets import randbelow

from _dafny import Seq, Set
from module_ import default__ as core


class Sampler:
    # @spec:pool @spec:voids @spec:sampling
    def __init__(self, pool, capacities, void_masks):
        cards, sizes, masks = tuple(pool), tuple(capacities), tuple(void_masks)
        if (len(sizes) != 4 or len(masks) != 3
                or any(type(x) is not int or not 0 <= x < 50 for x in cards)
                or len(set(cards)) != len(cards)
                or any(type(n) is not int or n < 0 for n in sizes)
                or sum(sizes) != len(cards)
                or any(type(m) is not int or not 0 <= m < 32 for m in masks)):
            raise ValueError("Invalid hidden pool, capacities or void masks")
        self._cards = sorted(cards)
        voids = Seq(Set(i for i in range(5) if m & (1 << i)) for m in masks)
        self._tree = core.Prepare(Seq(self._cards), Seq(sizes), voids)

    # @spec:sampling
    @property
    def total(self):
        return core.Size(self._tree)

    # @spec:sampling @spec:voids
    def at(self, rank):
        if type(rank) is not int or not 0 <= rank < self.total:
            raise ValueError("Invalid hidden-deal rank")
        buckets = [[], [], [], []]
        for card, dest in zip(self._cards, core.At(self._tree, rank), strict=True):
            buckets[dest].append(card)
        return tuple(map(tuple, buckets))

    # @spec:sampling
    def deal(self):
        if not self.total:
            raise ValueError("No legal deal")
        return self.at(randbelow(self.total))
