# Day 2: ring of 6 colours; sum of clockwise steps, in given order and in greedy furthest-first order.
import sys
from collections import Counter

C = "roygbv"


def step(pos, ch):
    return (C.index(ch) - pos) % 6 or 6


text = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()

pos = total = 0
for ch in text:
    d = step(pos, ch)
    total += d
    pos = (pos + d) % 6
print(total)

left = Counter(text)
pos = total = 0
for _ in range(len(text)):
    best = max((c for c in left if left[c]), key=lambda c: step(pos, c))
    d = step(pos, best)
    left[best] -= 1
    total += d
    pos = (pos + d) % 6
print(total)
