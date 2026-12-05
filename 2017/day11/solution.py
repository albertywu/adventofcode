# Hex grid with axial coords; distance = (|q|+|r|+|q+r|)/2. p1 = final distance, p2 = max distance along the path.
import sys
D = {"n": (0, -1), "s": (0, 1), "ne": (1, -1), "sw": (-1, 1), "nw": (-1, 0), "se": (1, 0)}
q = r = best = 0
for step in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split(","):
    dq, dr = D[step.strip()]
    q += dq; r += dr
    best = max(best, (abs(q) + abs(r) + abs(q + r)) // 2)
print((abs(q) + abs(r) + abs(q + r)) // 2)
print(best)
