# Day 7: key = (hand type from sorted card counts, card ranks). Part 2: J is a weak joker added to the biggest group.
import sys
from collections import Counter
rows = [l.split() for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().splitlines()]
def score(order, joker):
    def key(h):
        c = Counter(h)
        j = c.pop("J", 0) if joker else 0
        counts = sorted(c.values(), reverse=True) or [0]
        counts[0] += j
        return counts, [order.index(x) for x in h]
    ranked = sorted(rows, key=lambda r: key(r[0]))
    return sum((i + 1) * int(r[1]) for i, r in enumerate(ranked))
print(score("23456789TJQKA", False))
print(score("J23456789TQKA", True))
