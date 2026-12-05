# Enumerate all equipment loadouts; min cost that wins (part 1), max cost that loses (part 2).
import sys, re, itertools
bh, bd, ba = map(int, re.findall(r"\d+", open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read()))
W = [(8,4,0),(10,5,0),(25,6,0),(40,7,0),(74,8,0)]
A = [(0,0,0),(13,0,1),(31,0,2),(53,0,3),(75,0,4),(102,0,5)]
R = [(25,1,0),(50,2,0),(100,3,0),(20,0,1),(40,0,2),(80,0,3)]
rings = [()] + [(r,) for r in R] + list(itertools.combinations(R, 2))
def wins(d, a):
    pt = -(-bh // max(1, d - ba))
    bt = -(-100 // max(1, bd - a))
    return pt <= bt
best, worst = 10**9, 0
for w in W:
    for a in A:
        for rs in rings:
            items = [w, a, *rs]
            c, d, ar = (sum(i[k] for i in items) for k in range(3))
            if wins(d, ar): best = min(best, c)
            else: worst = max(worst, c)
print(best)
print(worst)
