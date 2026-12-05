# Day 20: BFS over the maze with portals as unit-cost edges. Part 2 adds a recursion level: inner portals go
# one level deeper, outer portals one level up (not allowed at level 0), and AA/ZZ only count at level 0.
import sys
from collections import deque

lines = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split("\n")
while lines and not lines[-1].strip(): lines.pop()
W = max(map(len, lines)); H = len(lines)
grid = [l.ljust(W) for l in lines]
def at(x, y): return grid[y][x] if 0 <= x < W and 0 <= y < H else " "

# portals: map open cell -> label; label -> list of cells
label_of = {}; cells = {}
for y in range(H):
    for x in range(W):
        if grid[y][x] != ".": continue
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            a, b = at(x + dx, y + dy), at(x + 2 * dx, y + 2 * dy)
            if a.isupper() and b.isupper():
                lab = a + b if dx + dy > 0 else b + a
                label_of[(x, y)] = lab; cells.setdefault(lab, []).append((x, y))
def outer(x, y): return x <= 2 or y <= 2 or x >= W - 3 or y >= H - 3
warp = {}
for lab, c in cells.items():
    if len(c) == 2: warp[c[0]] = c[1]; warp[c[1]] = c[0]
start, end = cells["AA"][0], cells["ZZ"][0]

def bfs(recursive):
    max_level = len(cells) + 1
    seen = {(start, 0)}; q = deque([(start, 0, 0)])
    while q:
        p, lv, d = q.popleft()
        if p == end and lv == 0: return d
        nxt = []
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            n = (p[0] + dx, p[1] + dy)
            if at(*n) == ".": nxt.append((n, lv))
        if p in warp:
            nl = lv
            if recursive: nl += -1 if outer(*p) else 1
            if 0 <= nl <= max_level: nxt.append((warp[p], nl))
        for n, nl in nxt:
            if (n, nl) not in seen: seen.add((n, nl)); q.append((n, nl, d + 1))
    return -1

print(bfs(False))
print(bfs(True))
