# Day 18: part 1 counts cube faces not touching another cube; part 2 flood-fills the surrounding air and counts only
# faces touching that outside air.
import sys
from collections import deque

cubes = {tuple(map(int, l.split(","))) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()}
DIRS = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)]
add = lambda p, d: (p[0] + d[0], p[1] + d[1], p[2] + d[2])
print(sum(add(c, d) not in cubes for c in cubes for d in DIRS))

lo = min(min(c) for c in cubes) - 1
hi = max(max(c) for c in cubes) + 1
start = (lo, lo, lo)
air, q = {start}, deque([start])
while q:
    p = q.popleft()
    for d in DIRS:
        n = add(p, d)
        if all(lo <= v <= hi for v in n) and n not in cubes and n not in air:
            air.add(n); q.append(n)
print(sum(add(c, d) in air for c in cubes for d in DIRS))
