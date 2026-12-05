# Day 24: BFS by minute over the set of reachable cells; a cell is blocked at time t if a blizzard that started in
# its row/column has wrapped onto it (checked with modular arithmetic). Part 2 = start->end->start->end.
import sys

g = [l for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split("\n") if l]
H, W = len(g) - 2, len(g[0]) - 2
start, end = (0, g[0].index(".")), (H + 1, g[-1].index("."))

def free(r, c, t):
    if (r, c) in (start, end): return True
    if not (1 <= r <= H and 1 <= c <= W): return False
    i, j = r - 1, c - 1
    return (g[r][1 + (j - t) % W] != ">" and g[r][1 + (j + t) % W] != "<" and
            g[1 + (i + t) % H][c] != "^" and g[1 + (i - t) % H][c] != "v")

def trip(a, b, t):
    cur = {a}
    while b not in cur:
        t += 1
        cur = {(r + dr, c + dc) for r, c in cur for dr, dc in ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1))
               if free(r + dr, c + dc, t)}
    return t

t1 = trip(start, end, 0)
print(t1)
print(trip(start, end, trip(end, start, t1)))
