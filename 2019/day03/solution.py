# Record first-visit step counts of wire 1 in a dict, walk wire 2 and look up crossings.
import sys
lines = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
D = {"R": (1, 0), "L": (-1, 0), "U": (0, 1), "D": (0, -1)}

def walk(path):
    x = y = s = 0
    for tok in path.split(","):
        dx, dy = D[tok[0]]
        for _ in range(int(tok[1:])):
            x += dx; y += dy; s += 1
            yield (x, y), s

first = {}
for p, s in walk(lines[0]):
    first.setdefault(p, s)
best1 = best2 = None
for p, s in walk(lines[1]):
    if p in first:
        d, t = abs(p[0]) + abs(p[1]), first[p] + s
        best1 = d if best1 is None else min(best1, d)
        best2 = t if best2 is None else min(best2, t)
print(best1)
print(best2)
