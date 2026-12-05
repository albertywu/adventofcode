# Day 24: part 1 iterates the flat 5x5 automaton until a layout repeats (biodiversity = bit mask).
# Part 2 is the same rules on recursively nested grids, tracked as a sparse set of (x, y, level) bugs.
import sys
from collections import Counter

MINUTES = 200
rows = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
start = {(x, y) for y in range(5) for x in range(5) if rows[y][x] == "#"}

def step(bugs, neighbors):
    counts = Counter(n for b in bugs for n in neighbors(b))
    return {c for c, k in counts.items() if k == 1 or (k == 2 and c not in bugs)}

def flat_neighbors(c):
    x, y = c
    return [(x + dx, y + dy) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)) if 0 <= x + dx < 5 and 0 <= y + dy < 5]

def rec_neighbors(c):
    x, y, l = c
    out = []
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        nx, ny = x + dx, y + dy
        if not (0 <= nx < 5 and 0 <= ny < 5): out.append((2 + dx, 2 + dy, l - 1))
        elif (nx, ny) == (2, 2):
            for i in range(5):
                out.append(((0 if dx > 0 else 4), i, l + 1) if dx else (i, (0 if dy > 0 else 4), l + 1))
        else: out.append((nx, ny, l))
    return out

bugs = start; seen = set()
while True:
    key = frozenset(bugs)
    if key in seen: break
    seen.add(key); bugs = step(bugs, flat_neighbors)
print(sum(1 << (y * 5 + x) for x, y in bugs))

bugs = {(x, y, 0) for x, y in start if (x, y) != (2, 2)}  # the centre cell is the inner grid
for _ in range(MINUTES): bugs = step(bugs, rec_neighbors)
print(len(bugs))
