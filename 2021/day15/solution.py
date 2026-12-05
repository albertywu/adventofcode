# Dijkstra with a heap from top-left to bottom-right; part 2 tiles the grid 5x5 with risk wrapping 9 -> 1.
import heapq, sys

def lowest_risk(grid):
    h, w = len(grid), len(grid[0])
    dist = [[1 << 60] * w for _ in range(h)]
    dist[0][0] = 0
    pq = [(0, 0, 0)]
    while pq:
        d, y, x = heapq.heappop(pq)
        if (y, x) == (h - 1, w - 1): return d
        if d > dist[y][x]: continue
        for ny, nx in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
            if 0 <= ny < h and 0 <= nx < w and d + grid[ny][nx] < dist[ny][nx]:
                dist[ny][nx] = d + grid[ny][nx]
                heapq.heappush(pq, (dist[ny][nx], ny, nx))

grid = [[int(c) for c in l] for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()]
h, w = len(grid), len(grid[0])
big = [[(grid[y % h][x % w] + y // h + x // w - 1) % 9 + 1 for x in range(5 * w)] for y in range(5 * h)]
print(lowest_risk(grid))
print(lowest_risk(big))
