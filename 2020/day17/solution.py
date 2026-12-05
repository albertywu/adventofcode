# Sparse Conway cubes: count neighbours of active cells in a dict; run 6 cycles in 3 and 4 dimensions.
import sys
from itertools import product
grid = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()

def run(dim):
    active = {(x, y) + (0,) * (dim - 2) for y, row in enumerate(grid) for x, c in enumerate(row) if c == "#"}
    deltas = [d for d in product((-1, 0, 1), repeat=dim) if any(d)]
    for _ in range(6):
        cnt = {}
        for p in active:
            for d in deltas:
                q = tuple(a + b for a, b in zip(p, d))
                cnt[q] = cnt.get(q, 0) + 1
        active = {p for p, n in cnt.items() if n == 3 or (n == 2 and p in active)}
    return len(active)

print(run(3))
print(run(4))
