# Smallest group size first (iterate k), minimise product among sum-matching combos,
# accepting a combo only if the remaining packages split into the other groups.
import sys
from itertools import combinations

def can_split(items, groups, target):
    if groups == 1:
        return True
    def go(i, s, chosen):
        if s == target:
            rest = [x for j, x in enumerate(items) if j not in chosen]
            return can_split(rest, groups - 1, target)
        if s > target or i == len(items):
            return False
        return go(i + 1, s + items[i], chosen | {i}) or go(i + 1, s, chosen)
    return go(0, 0, frozenset())

def solve(w, groups):
    target = sum(w) // groups
    for k in range(1, len(w) + 1):
        best = None
        for c in combinations(w, k):
            if sum(c) != target:
                continue
            qe = 1
            for x in c:
                qe *= x
            if best is not None and qe >= best:
                continue
            rest = list(w)
            for x in c:
                rest.remove(x)
            if can_split(rest, groups - 1, target):
                best = qe
        if best is not None:
            return best

w = [int(x) for x in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()]
print(solve(w, 3))
print(solve(w, 4))
