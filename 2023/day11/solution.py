# Day 11: sum of pairwise Manhattan distances after expanding empty rows/cols.
# Map each coordinate to an expanded coordinate, then sum pair distances per axis via sorted prefix sums.
import sys

lines = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
gal = [(r, c) for r, l in enumerate(lines) for c, ch in enumerate(l) if ch == "#"]
rows = {r for r, _ in gal}
cols = {c for _, c in gal}


def solve(factor):
    def axis(vals, occupied):
        # expanded coordinate of each value, sorted
        out = []
        for v in vals:
            empty = sum(1 for k in range(v) if k not in occupied)
            out.append(v + empty * (factor - 1))
        out.sort()
        total = 0
        prefix = 0
        for i, x in enumerate(out):
            total += x * i - prefix
            prefix += x
        return total

    return axis([r for r, _ in gal], rows) + axis([c for _, c in gal], cols)


print(solve(2))
print(solve(1000000))
