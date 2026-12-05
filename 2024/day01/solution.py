# Day 1: sort both columns and pair them (part 1); weight left values by occurrences in right (part 2).
import sys
from collections import Counter
p = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
rows = [list(map(int, l.split())) for l in open(p) if l.strip()]
a = sorted(r[0] for r in rows); b = sorted(r[1] for r in rows)
c = Counter(b)
print(sum(abs(x - y) for x, y in zip(a, b)))
print(sum(x * c[x] for x in a))
