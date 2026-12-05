# Brute-force the range: digits non-decreasing; part 1 needs a run >= 2, part 2 a run of exactly 2.
import sys
from itertools import groupby
lo, hi = map(int, open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("-"))
p1 = p2 = 0
for n in range(lo, hi + 1):
    s = str(n)
    if list(s) != sorted(s):
        continue
    runs = [len(list(g)) for _, g in groupby(s)]
    p1 += max(runs) >= 2
    p2 += 2 in runs
print(p1)
print(p2)
