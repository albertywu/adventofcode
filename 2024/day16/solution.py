# Dijkstra over (cell, direction) states from S and, on the reversed graph, from E.
# Part 2 counts tiles whose forward + backward distance sums to the best score.
import heapq, sys

path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
g = open(path).read().split()
H, W = len(g), len(g[0])
DIRS = [(0, 1), (1, 0), (0, -1), (-1, 0)]
for y in range(H):
    for x in range(W):
        if g[y][x] == "S": S = (y, x)
        if g[y][x] == "E": E = (y, x)

def dijkstra(starts, reverse):
    dist = {}
    pq = [(0, y, x, d) for (y, x, d) in starts]
    heapq.heapify(pq)
    while pq:
        c, y, x, d = heapq.heappop(pq)
        if (y, x, d) in dist:
            continue
        dist[(y, x, d)] = c
        dy, dx = DIRS[d]
        if reverse:
            dy, dx = -dy, -dx
        ny, nx = y + dy, x + dx
        if g[ny][nx] != "#":
            heapq.heappush(pq, (c + 1, ny, nx, d))
        for nd in ((d + 1) % 4, (d - 1) % 4):
            heapq.heappush(pq, (c + 1000, y, x, nd))
    return dist

fwd = dijkstra([(S[0], S[1], 0)], False)
best = min(fwd.get((E[0], E[1], d), 1 << 60) for d in range(4))
bwd = dijkstra([(E[0], E[1], d) for d in range(4)], True)
tiles = {(y, x) for (y, x, d), c in fwd.items() if c + bwd.get((y, x, d), 1 << 60) == best}
print(best)
print(len(tiles))
