# Hex grid in axial coordinates: flip tiles per path, then 100 rounds of the black-tile automaton.
import sys
D = {"e": (1, 0), "w": (-1, 0), "ne": (1, -1), "nw": (0, -1), "se": (0, 1), "sw": (-1, 1)}
black = set()
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split():
    q = r = i = 0
    while i < len(line):
        k = line[i:i + 2] if line[i] in "ns" else line[i]
        i += len(k)
        q += D[k][0]; r += D[k][1]
    black ^= {(q, r)}
print(len(black))
for _ in range(100):
    cnt = {}
    for q, r in black:
        for dq, dr in D.values():
            p = (q + dq, r + dr)
            cnt[p] = cnt.get(p, 0) + 1
    black = {p for p, n in cnt.items() if n == 2 or (n == 1 and p in black)}
print(len(black))
