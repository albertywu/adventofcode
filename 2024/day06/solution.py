# Day 6: simulate the guard (turn right at '#'). Part 2: try an obstacle on each visited cell, detect loops by repeated (pos, dir).
import sys
g = [l.strip() for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()]
H, W = len(g), len(g[0])
walls = {(r, c) for r in range(H) for c in range(W) if g[r][c] == "#"}
start = next((r, c) for r in range(H) for c in range(W) if g[r][c] == "^")
D = [(-1, 0), (0, 1), (1, 0), (0, -1)]

def walk(extra):
    r, c = start; d = 0
    seen = set()
    while True:
        if (r, c, d) in seen: return None
        seen.add((r, c, d))
        nr, nc = r + D[d][0], c + D[d][1]
        if not (0 <= nr < H and 0 <= nc < W): return {(a, b) for a, b, _ in seen}
        if (nr, nc) in walls or (nr, nc) == extra: d = (d + 1) % 4
        else: r, c = nr, nc

path = walk(None)
print(len(path))
print(sum(1 for p in path if p != start and walk(p) is None))
