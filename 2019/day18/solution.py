# Day 18: reduce the maze to a graph of starts + keys (BFS gives distance and doors on the way), then Dijkstra
# over (robot positions, collected keys). Part 2 splits the vault into four quadrants around the start.
import sys, heapq
from collections import deque

def solve(grid):
    H, W = len(grid), len(grid[0])
    nodes = []  # (x, y)
    starts = [(x, y) for y in range(H) for x in range(W) if grid[y][x] == "@"]
    keys = {grid[y][x]: (x, y) for y in range(H) for x in range(W) if grid[y][x].islower()}
    names = sorted(keys)
    kbit = {k: 1 << i for i, k in enumerate(names)}
    sources = starts + [keys[k] for k in names]
    R = len(starts)

    def edges(src):
        seen = {src: (0, 0)}; q = deque([src]); out = []
        while q:
            p = q.popleft(); d, need = seen[p]
            c = grid[p[1]][p[0]]
            if p != src and c.islower(): out.append((names.index(c), d, need))
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                n = (p[0] + dx, p[1] + dy); ch = grid[n[1]][n[0]]
                if ch == "#" or n in seen: continue
                seen[n] = (d + 1, need | (kbit[ch.lower()] if ch.isupper() and ch.lower() in kbit else 0))
                q.append(n)
        return out
    graph = [edges(s) for s in sources]
    full = (1 << len(names)) - 1
    start = (tuple(range(R)), 0)
    best = {start: 0}; heap = [(0, start)]
    while heap:
        d, state = heapq.heappop(heap)
        if best.get(state) != d: continue
        pos, mask = state
        if mask == full: return d
        for i, p in enumerate(pos):
            for k, dist, need in graph[p]:
                if mask >> k & 1 or need & ~mask: continue
                ns = (pos[:i] + (R + k,) + pos[i + 1:], mask | 1 << k)
                nd = d + dist
                if nd < best.get(ns, 1 << 60):
                    best[ns] = nd; heapq.heappush(heap, (nd, ns))

grid = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
print(solve(grid))
sx, sy = next((x, y) for y in range(len(grid)) for x in range(len(grid[0])) if grid[y][x] == "@")
rows = [list(r) for r in grid]
for dy, row in zip((-1, 0, 1), ("@#@", "###", "@#@")):
    for dx, c in zip((-1, 0, 1), row): rows[sy + dy][sx + dx] = c
print(solve(["".join(r) for r in rows]))
