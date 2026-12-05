# Day 3: count squares (axis-aligned; then any rotation) whose four corners are all trees.
# Every square has one edge vector (a, b), a > 0, b >= 0; rows are bitmasks so one AND tests a whole row of corners.
import sys

grid = [l for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split("\n") if l]
H = len(grid)
R = [sum(1 << x for x, ch in enumerate(r) if ch == "#") for r in grid]  # bit x = tree at column x


def shift(m, k):  # bit (x + k) -> bit x
    return m >> k if k >= 0 else m << -k


def count(axis_only):
    n = 0
    for a in range(1, H):
        for b in range(0, 1 if axis_only else H - a):
            for y in range(H - a - b):
                n += (R[y] & shift(R[y + b], a) & shift(R[y + a + b], a - b) & shift(R[y + a], -b)).bit_count()
    return n


print(count(True))
print(count(False))
