from collections import Counter, defaultdict
from itertools import product
from unittest import TestCase
from unittest.mock import patch

from sampler import Sampler


class HiddenDeals(TestCase):
    # @spec:pool
    def test_boundary(self):
        for pool, sizes, masks in [
            ([1, 1], [2, 0, 0, 0], [0]*3),
            ([-1], [1, 0, 0, 0], [0]*3),
            ([50], [1, 0, 0, 0], [0]*3),
            ([True], [1, 0, 0, 0], [0]*3),
            ([0], [0]*4, [0]*3),
            ([], [0]*3, [0]*3),
            ([], [-1, 1, 0, 0], [0]*3),
            ([], [0.0]*4, [0]*3),
            ([], [0]*4, [0]*4),
            ([], [0]*4, [0, 32, 0]),
        ]:
            with self.assertRaises(ValueError):
                Sampler(pool, sizes, masks)
        cards = [21, 0, 20, 1]
        a = Sampler(cards, [1]*4, [0]*3)
        b = Sampler([1, 20, 0, 21], [1]*4, [0]*3)
        self.assertEqual(cards, [21, 0, 20, 1])
        self.assertEqual(a.total, 24)
        for r in range(a.total):
            self.assertEqual(a.at(r), b.at(r))

    # @spec:voids
    def test_each_suit_can_be_excluded(self):
        for suit in range(5):
            for opponent in range(3):
                with self.subTest(suit=suit, opponent=opponent):
                    sizes, masks = [0]*4, [0]*3
                    sizes[opponent], masks[opponent] = 1, 1 << suit
                    self.assertEqual(Sampler([10*suit], sizes, masks).total, 0)
                    masks[opponent] = 0
                    self.assertEqual(Sampler([10*suit], sizes, masks).total, 1)

    # @spec:voids
    def test_exhaustive(self):
        # Enumerate destinations independently of the counting recurrence.
        cards = [0, 10, 20]
        choices = list(product(range(4), repeat=3))
        sizes = {tuple(row.count(i) for i in range(4)) for row in choices}
        for masks in product(range(8), repeat=3):
            expected = defaultdict(list)
            for row in choices:
                if any(b != 3 and masks[b] & (1 << suit) for suit, b in enumerate(row)):
                    continue
                deal = tuple(tuple(x for x, dest in zip(cards, row) if dest == b)
                             for b in range(4))
                expected[tuple(map(len, deal))].append(deal)
            for cap in sizes:
                sampler = Sampler(cards, cap, masks)
                self.assertEqual([sampler.at(i) for i in range(sampler.total)],
                                 expected[cap], (cap, masks))

    # @spec:bias
    def test_unequal_branches(self):
        sampler = Sampler([0, 10, 20], [1, 1, 1, 0], [0, 0, 2])
        self.assertEqual(sampler.total, 4)
        counts = Counter(sampler.at(i).index((0,)) for i in range(4))
        self.assertEqual(counts, {0: 1, 1: 1, 2: 2})

    # @spec:sampling
    def test_sampling(self):
        impossible = Sampler([0], [1, 0, 0, 0], [1, 0, 0])
        self.assertEqual(impossible.total, 0)
        with self.assertRaises(ValueError):
            impossible.deal()
        self.assertEqual(Sampler([], [0]*4, [0]*3).deal(), ((), (), (), ()))
        self.assertEqual(Sampler([49], [0, 0, 0, 1], [31]*3).deal(), ((), (), (), (49,)))
        sampler = Sampler([0, 1, 2], [1, 1, 1, 0], [0]*3)
        for rank in (-1, 6, 1.5, True):
            with self.assertRaises(ValueError):
                sampler.at(rank)
        with patch("sampler.randbelow", return_value=5) as draw:
            self.assertEqual(sampler.deal(), ((2,), (1,), (0,), ()))
            draw.assert_called_once_with(6)

    # @spec:sampling @spec:voids
    def test_full_pool(self):
        sampler = Sampler(range(38), [12, 12, 12, 2], [0]*3)
        self.assertEqual(sampler.total, 2379466429052403600)
        for rank in (0, 2**53 + 1, sampler.total - 1):
            deal = sampler.at(rank)
            self.assertEqual(list(map(len, deal)), [12, 12, 12, 2])
            self.assertEqual(sorted(x for hand in deal for x in hand), list(range(38)))
