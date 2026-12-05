# Day 17: Dijkstra over (row, col, axis of last move); each step turns 90 degrees and slides lo..hi cells.
import sys, heapq

grid = [list(map(int, l)) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()]
H, W = len(grid), len(grid[0])

def solve(lo, hi):
    INF = float("inf")
    dist = {}
    pq = [(0, 0, 0, 0), (0, 0, 0, 1)]  # cost, r, c, axis of last move (0 = vertical, 1 = horizontal)
    while pq:
        d, r, c, ax = heapq.heappop(pq)
        if (r, c, ax) in dist: continue
        dist[(r, c, ax)] = d
        if (r, c) == (H - 1, W - 1): return d
        for sign in (-1, 1):
            cost, nr, nc = d, r, c
            for k in range(1, hi + 1):
                if ax == 0: nc = c + sign * k   # last move vertical -> go horizontally
                else: nr = r + sign * k
                if not (0 <= nr < H and 0 <= nc < W): break
                cost += grid[nr][nc]
                if k >= lo and (nr, nc, 1 - ax) not in dist:
                    heapq.heappush(pq, (cost, nr, nc, 1 - ax))

print(solve(1, 3))
print(solve(4, 10))
