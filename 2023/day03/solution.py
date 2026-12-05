# Day 3: scan numbers; a number is a part if any neighbour is a symbol. '*' touching exactly two numbers is a gear.
import sys
from collections import defaultdict
g = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
H, W = len(g), len(g[0])
p1 = 0
gears = defaultdict(list)
for r in range(H):
    c = 0
    while c < W:
        if not g[r][c].isdigit():
            c += 1; continue
        e = c
        while e < W and g[r][e].isdigit(): e += 1
        n = int(g[r][c:e])
        part = False
        for rr in range(max(0, r - 1), min(H, r + 2)):
            for cc in range(max(0, c - 1), min(W, e + 1)):
                ch = g[rr][cc]
                if not ch.isdigit() and ch != ".":
                    part = True
                    if ch == "*": gears[(rr, cc)].append(n)
        if part: p1 += n
        c = e
print(p1)
print(sum(v[0] * v[1] for v in gears.values() if len(v) == 2))
