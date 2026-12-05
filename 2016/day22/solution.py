# Part 1: count viable pairs. Part 2: BFS over (empty node, goal data) positions; huge nodes act as walls.
import re, sys
from collections import deque
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
nodes = {}
for l in open(path):
    m = re.match(r"/dev/grid/node-x(\d+)-y(\d+)\s+(\d+)T\s+(\d+)T\s+(\d+)T", l)
    if m:
        x, y, size, used, avail = map(int, m.groups())
        nodes[(x, y)] = (size, used, avail)

print(sum(1 for a, (_, ua, _) in nodes.items() for b, (_, _, ab) in nodes.items()
          if a != b and ua > 0 and ua <= ab))

empty = next(p for p, v in nodes.items() if v[1] == 0)
esize = nodes[empty][0]
wall = {p for p, v in nodes.items() if v[1] > esize}
W = max(x for x, _ in nodes)
start = (empty, (W, 0))
seen = {start}
q = deque([(start, 0)])
while q:
    (e, g), d = q.popleft()
    if g == (0, 0):
        print(d)
        break
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        n = (e[0] + dx, e[1] + dy)
        if n not in nodes or n in wall:
            continue
        s = (n, e if n == g else g)
        if s not in seen:
            seen.add(s)
            q.append((s, d + 1))
