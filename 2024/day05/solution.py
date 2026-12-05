# Day 5: rules a|b as a set; an update is valid if sorting by the rules keeps it unchanged. Part 2 sums middles of re-sorted bad ones.
import sys
from functools import cmp_to_key
rules, ups = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n\n")
R = {tuple(map(int, l.split("|"))) for l in rules.split("\n")}
key = cmp_to_key(lambda a, b: -1 if (a, b) in R else 1 if (b, a) in R else 0)
p1 = p2 = 0
for l in ups.split("\n"):
    u = list(map(int, l.split(",")))
    s = sorted(u, key=key)
    if s == u: p1 += u[len(u) // 2]
    else: p2 += s[len(s) // 2]
print(p1)
print(p2)
