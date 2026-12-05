# Part 1: count ids with a letter appearing exactly 2x / 3x. Part 2: find the pair differing in one position.
import sys
from collections import Counter
ids = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
c2 = c3 = 0
for s in ids:
    v = set(Counter(s).values())
    c2 += 2 in v
    c3 += 3 in v
print(c2 * c3)
for i, a in enumerate(ids):
    for b in ids[i + 1:]:
        d = [k for k in range(len(a)) if a[k] != b[k]]
        if len(d) == 1:
            print(a[:d[0]] + a[d[0] + 1:])
            sys.exit()
