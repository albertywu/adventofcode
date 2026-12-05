# Part 1: count distinct reduced directions from each asteroid. Part 2: from the best one, sweep
# clockwise from "up", vaporizing the nearest asteroid per direction each rotation; take the 200th.
import sys
from math import atan2, gcd, pi

grid = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
rocks = [(x, y) for y, row in enumerate(grid) for x, c in enumerate(row) if c == "#"]

def direction(a, b):
    dx, dy = b[0] - a[0], b[1] - a[1]
    g = gcd(abs(dx), abs(dy))
    return dx // g, dy // g

best = max(rocks, key=lambda a: len({direction(a, b) for b in rocks if b != a}))
print(len({direction(best, b) for b in rocks if b != best}))

by_dir = {}
for b in rocks:
    if b != best:
        by_dir.setdefault(direction(best, b), []).append(b)
for lst in by_dir.values():
    lst.sort(key=lambda b: abs(b[0] - best[0]) + abs(b[1] - best[1]), reverse=True)  # nearest last
order = sorted(by_dir, key=lambda d: atan2(d[0], -d[1]) % (2 * pi))
count = 0
while True:
    for d in order:
        if by_dir[d]:
            x, y = by_dir[d].pop()
            count += 1
            if count == 200:
                print(x * 100 + y)
                sys.exit()
