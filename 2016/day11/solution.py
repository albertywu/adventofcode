# BFS over states canonicalised as (elevator, sorted (generator floor, chip floor) pairs), since elements are interchangeable.
import sys, re
from collections import deque
floors = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().splitlines()
gen, chip = {}, {}
for f, line in enumerate(floors):
    for e in re.findall(r"(\w+) generator", line): gen[e] = f
    for e in re.findall(r"(\w+)-compatible microchip", line): chip[e] = f

def solve(pairs):
    start = (0, tuple(sorted(pairs)))
    goal = (3, tuple([(3, 3)] * len(pairs)))
    seen = {start}; q = deque([(start, 0)])
    while q:
        (e, ps), d = q.popleft()
        if (e, ps) == goal: return d
        flat = [x for p in ps for x in p]  # even index = generator, odd = chip
        here = [i for i, f in enumerate(flat) if f == e]
        moves = [(i,) for i in here] + [(i, j) for a, i in enumerate(here) for j in here[a+1:]]
        for ne in (e - 1, e + 1):
            if not 0 <= ne <= 3: continue
            for m in moves:
                n = flat[:]
                for i in m: n[i] = ne
                np_ = tuple(sorted((n[k], n[k+1]) for k in range(0, len(n), 2)))
                gens = {g for g, _ in np_}
                if any(c != g and c in gens for g, c in np_): continue
                s = (ne, np_)
                if s not in seen:
                    seen.add(s); q.append((s, d + 1))

base = [(gen[e], chip[e]) for e in gen]
print(solve(base))
print(solve(base + [(0, 0), (0, 0)]))
