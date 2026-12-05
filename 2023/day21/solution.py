# Day 21: BFS distances on the infinitely tiled map. Part 2: reachable count is quadratic in k for steps = r + k*size, so fit through k=0,1,2.
import sys

grid = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
n = len(grid)
sr, sc = next((r, row.index("S")) for r, row in enumerate(grid) if "S" in row)

def distances(limit):
    dist = {(sr, sc): 0}
    frontier = [(sr, sc)]
    for d in range(1, limit + 1):
        nxt = []
        for r, c in frontier:
            for nr, nc in ((r + 1, c), (r - 1, c), (r, c + 1), (r, c - 1)):
                if (nr, nc) not in dist and grid[nr % n][nc % n] != "#":
                    dist[(nr, nc)] = d
                    nxt.append((nr, nc))
        frontier = nxt
    return dist

STEPS = 26501365
r, k = STEPS % n, STEPS // n
dist = distances(r + 2 * n)

def reach(steps):
    return sum(1 for d in dist.values() if d <= steps and d % 2 == steps % 2)

print(reach(64))
a0, a1, a2 = (reach(r + i * n) for i in range(3))
print(a0 + k * (a1 - a0) + k * (k - 1) // 2 * (a2 - 2 * a1 + a0))
