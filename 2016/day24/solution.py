# BFS from each numbered location for pairwise distances, then bitmask DP (TSP) for path and return-trip.
import sys
from collections import deque
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
grid = open(path).read().split()
pts = {int(c): (x, y) for y, r in enumerate(grid) for x, c in enumerate(r) if c.isdigit()}
n = len(pts)

def bfs(src):
    dist = {src: 0}
    q = deque([src])
    while q:
        x, y = q.popleft()
        for nx, ny in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
            if grid[ny][nx] != "#" and (nx, ny) not in dist:
                dist[(nx, ny)] = dist[(x, y)] + 1
                q.append((nx, ny))
    return dist

d = [[0] * n for _ in range(n)]
for i in range(n):
    dist = bfs(pts[i])
    for j in range(n):
        d[i][j] = dist[pts[j]]

INF = float("inf")
full = (1 << n) - 1
dp = [[INF] * n for _ in range(1 << n)]
dp[1][0] = 0
for mask in range(1 << n):
    for last in range(n):
        cur = dp[mask][last]
        if cur == INF:
            continue
        for nxt in range(n):
            if not mask >> nxt & 1:
                m2 = mask | 1 << nxt
                dp[m2][nxt] = min(dp[m2][nxt], cur + d[last][nxt])
print(min(dp[full][i] for i in range(n)))
print(min(dp[full][i] + d[i][0] for i in range(n)))
