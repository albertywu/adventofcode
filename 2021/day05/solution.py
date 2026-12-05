# Rasterize each segment onto a grid of counters; count cells covered >= 2 times (axis-aligned only, then with diagonals).
import sys
from collections import Counter
segs = []
for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    if l.strip():
        a, b = l.split("->")
        x1, y1 = map(int, a.split(","))
        x2, y2 = map(int, b.split(","))
        segs.append((x1, y1, x2, y2))

def overlaps(diagonals):
    g = Counter()
    for x1, y1, x2, y2 in segs:
        dx = (x2 > x1) - (x2 < x1)
        dy = (y2 > y1) - (y2 < y1)
        if dx and dy and not diagonals:
            continue
        for i in range(max(abs(x2 - x1), abs(y2 - y1)) + 1):
            g[(x1 + i * dx, y1 + i * dy)] += 1
    return sum(v >= 2 for v in g.values())

print(overlaps(False))
print(overlaps(True))
