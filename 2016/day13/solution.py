# BFS over the implicit maze; part 1 = steps to (31,39), part 2 = cells reachable within 50 steps.
import sys
from collections import deque

fav = int(open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read())
TARGET = (31, 39)

def is_open(x, y):
    return bin(x*x + 3*x + 2*x*y + y + y*y + fav).count("1") % 2 == 0

dist = {(1, 1): 0}
q = deque([(1, 1)])
while q:
    x, y = q.popleft()
    for nx, ny in ((x+1, y), (x-1, y), (x, y+1), (x, y-1)):
        if nx >= 0 and ny >= 0 and (nx, ny) not in dist and is_open(nx, ny):
            dist[(nx, ny)] = dist[(x, y)] + 1
            if dist[(nx, ny)] < 200:
                q.append((nx, ny))
print(dist[TARGET])
print(sum(1 for d in dist.values() if d <= 50))
