# Day 1: first/last digit per line; part 2 also accepts spelled-out digits (overlaps allowed).
import sys
W = "one two three four five six seven eight nine".split()
def val(line, words):
    ds = []
    for i, c in enumerate(line):
        if c.isdigit(): ds.append(int(c))
        elif words:
            for k, w in enumerate(W):
                if line.startswith(w, i): ds.append(k + 1)
    return ds[0] * 10 + ds[-1] if ds else 0
lines = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
print(sum(val(l, False) for l in lines))
print(sum(val(l, True) for l in lines))
