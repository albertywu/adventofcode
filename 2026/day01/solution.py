# Day 1: product of the three most / least common IDs.
import sys
from collections import Counter

counts = Counter(open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split())
by_freq = sorted(counts.items(), key=lambda kv: kv[1])
prod = lambda items: int(items[0][0]) * int(items[1][0]) * int(items[2][0])
print(prod(by_freq[::-1][:3]))
print(prod(by_freq[:3]))
