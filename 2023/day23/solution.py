# Day 23: compress the maze into a graph of junctions (edge = corridor length), then DFS for the longest simple path. Part 1 obeys slopes, part 2 ignores them.
import sys

grid = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
H, W = len(grid), len(grid[0])
start = (0, grid[0].index("."))
end = (H - 1, grid[-1].index("."))
SLOPE = {">": (0, 1), "<": (0, -1), "^": (-1, 0), "v": (1, 0)}

def neighbors(r, c, slopes):
    ch = grid[r][c]
    moves = [SLOPE[ch]] if slopes and ch in SLOPE else [(0, 1), (0, -1), (1, 0), (-1, 0)]
    for dr, dc in moves:
        nr, nc = r + dr, c + dc
        if 0 <= nr < H and 0 <= nc < W and grid[nr][nc] != "#":
            yield nr, nc

def longest(slopes):
    free = lambda r, c: sum(grid[a][b] != "#" for a, b in neighbors(r, c, False))
    nodes = {start, end} | {(r, c) for r in range(H) for c in range(W) if grid[r][c] != "#" and free(r, c) > 2}
    ids = {n: i for i, n in enumerate(nodes)}
    edges = [[] for _ in nodes]
    for node in nodes:
        for first in neighbors(*node, slopes):
            prev, cur, length = node, first, 1
            while cur not in nodes:
                nxt = [n for n in neighbors(*cur, slopes) if n != prev]
                if not nxt: break
                prev, cur, length = cur, nxt[0], length + 1
            if cur in nodes: edges[ids[node]].append((ids[cur], length))
    goal = ids[end]
    best = -1
    def dfs(u, seen, dist):
        nonlocal best
        if u == goal:
            best = max(best, dist); return
        for v, w in edges[u]:
            if not seen >> v & 1: dfs(v, seen | 1 << v, dist + w)
    dfs(ids[start], 1 << ids[start], 0)
    return best

print(longest(True))
print(longest(False))
