# Day 9: extrapolate with repeated differences; next value = sum of last elements, previous = alternating sum of firsts.
import sys
def extrap(v):
    if not any(v): return 0
    return v[-1] + extrap([b - a for a, b in zip(v, v[1:])])
rows = [list(map(int, l.split())) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().splitlines()]
print(sum(extrap(r) for r in rows))
print(sum(extrap(r[::-1]) for r in rows))
