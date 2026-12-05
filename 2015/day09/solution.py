# Day 9: shortest and longest Hamiltonian path over all permutations of the (few) locations.
import sys
from itertools import permutations

dist = {}
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    if line.strip():
        a, _, b, _, d = line.split()
        dist[a, b] = dist[b, a] = int(d)
places = sorted({p for pair in dist for p in pair})
totals = [sum(dist[p[i], p[i + 1]] for i in range(len(p) - 1)) for p in permutations(places)]
print(min(totals))
print(max(totals))
