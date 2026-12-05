# Day 10: DFS uphill from each 0; part 1 counts distinct reachable 9s, part 2 counts distinct trails (paths).
import sys
g = [list(map(int, l.strip())) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()]
H, W = len(g), len(g[0])
def walk(r, c, ends):
    if g[r][c] == 9:
        ends.append((r, c)); return
    for dr, dc in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        y, x = r + dr, c + dc
        if 0 <= y < H and 0 <= x < W and g[y][x] == g[r][c] + 1: walk(y, x, ends)
p1 = p2 = 0
for r in range(H):
    for c in range(W):
        if g[r][c] == 0:
            e = []; walk(r, c, e)
            p1 += len(set(e)); p2 += len(e)
print(p1)
print(p2)
