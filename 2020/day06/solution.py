# Day 6: per blank-line group, part 1 sums size of union of answers, part 2 size of intersection.
import sys
groups = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n\n")
sets = [[set(p) for p in g.split()] for g in groups]
print(sum(len(set.union(*g)) for g in sets))
print(sum(len(set.intersection(*g)) for g in sets))
