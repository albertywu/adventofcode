# Day 2: per game take the max of each colour seen; part 1 checks against 12/13/14, part 2 sums the products.
import sys
lim = {"red": 12, "green": 13, "blue": 14}
p1 = p2 = 0
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().splitlines():
    head, rest = line.split(": ")
    mx = {"red": 0, "green": 0, "blue": 0}
    for part in rest.replace(";", ",").split(", "):
        n, c = part.split()
        mx[c] = max(mx[c], int(n))
    if all(mx[c] <= lim[c] for c in lim): p1 += int(head.split()[1])
    p2 += mx["red"] * mx["green"] * mx["blue"]
print(p1)
print(p2)
