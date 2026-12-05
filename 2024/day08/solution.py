# Day 8: for each ordered pair of same-frequency antennas, extend the line beyond the first (one step for part 1, all steps for part 2).
import sys
from collections import defaultdict
g = [l.strip() for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()]
H, W = len(g), len(g[0])
ant = defaultdict(list)
for r in range(H):
    for c in range(W):
        if g[r][c] != ".": ant[g[r][c]].append((r, c))
a1, a2 = set(), set()
for pts in ant.values():
    for (r1, c1) in pts:
        for (r2, c2) in pts:
            if (r1, c1) == (r2, c2): continue
            dr, dc = r1 - r2, c1 - c2
            r, c, k = r1, c1, 0
            while 0 <= r < H and 0 <= c < W:
                a2.add((r, c))
                if k == 1: a1.add((r, c))
                r += dr; c += dc; k += 1
print(len(a1))
print(len(a2))
