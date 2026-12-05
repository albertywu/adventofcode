# Day 14: roll rocks north and sum load; part 2 runs 1e9 spin cycles using cycle detection on the grid state.
import sys

def tilt_north(g):
    h, w = len(g), len(g[0])
    g = [list(r) for r in g]
    for c in range(w):
        free = 0
        for r in range(h):
            if g[r][c] == '#': free = r + 1
            elif g[r][c] == 'O':
                g[r][c] = '.'; g[free][c] = 'O'; free += 1
    return [''.join(r) for r in g]

def rotate_cw(g):
    return [''.join(row[c] for row in reversed(g)) for c in range(len(g[0]))]

def spin(g):
    for _ in range(4):
        g = rotate_cw(tilt_north(g))
    return g

def load(g):
    return sum(r.count('O') * (len(g) - i) for i, r in enumerate(g))

grid = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
print(load(tilt_north(grid)))
seen, g, i = {}, grid, 0
total = 1_000_000_000
while i < total:
    key = tuple(g)
    if key in seen:
        i += (total - i) // (i - seen[key]) * (i - seen[key])
        seen = {}
        if i >= total: break
    seen[key] = i
    g = spin(g); i += 1
print(load(g))
