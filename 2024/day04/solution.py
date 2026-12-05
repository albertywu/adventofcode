# Day 4: count XMAS in 8 directions; part 2 counts X-shaped MAS (both diagonals are MAS/SAM around an A).
import sys
g = [l.strip() for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()]
H, W = len(g), len(g[0])
p1 = p2 = 0
for r in range(H):
    for c in range(W):
        for dr in (-1, 0, 1):
            for dc in (-1, 0, 1):
                if (dr or dc) and all(0 <= r + dr * k < H and 0 <= c + dc * k < W and g[r + dr * k][c + dc * k] == "XMAS"[k] for k in range(4)):
                    p1 += 1
        if g[r][c] == "A" and 0 < r < H - 1 and 0 < c < W - 1:
            d1 = {g[r - 1][c - 1], g[r + 1][c + 1]}
            d2 = {g[r - 1][c + 1], g[r + 1][c - 1]}
            if d1 == d2 == {"M", "S"}: p2 += 1
print(p1)
print(p2)
