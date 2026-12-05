# Parse ranges + IDs; p1 counts IDs inside any range; p2 sums the size of the merged range union.
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
top, bottom = open(path).read().strip().split("\n\n")
ranges = sorted(tuple(map(int, l.split("-"))) for l in top.split("\n"))
ids = [int(x) for x in bottom.split()]
print(sum(any(a <= i <= b for a, b in ranges) for i in ids))
total, hi = 0, -1
for a, b in ranges:
    a = max(a, hi + 1)
    if b >= a:
        total += b - a + 1
        hi = b
print(total)
