# Align scanners to scanner 0: for each of the 24 rotations, vote on translation offsets; >= 12 votes = match.
import sys
from itertools import permutations, product
from collections import Counter

def rotations():
    out = []
    for perm in permutations(range(3)):
        parity = sum(perm[i] > perm[j] for i in range(3) for j in range(i + 1, 3)) % 2
        for signs in product((1, -1), repeat=3):
            if (parity + signs.count(-1)) % 2 == 0:
                out.append((perm, signs))
    return out

ROTS = rotations()
rot = lambda p, r: tuple(r[1][i] * p[r[0][i]] for i in range(3))

def align(known, beacons):
    for r in ROTS:
        rotated = [rot(p, r) for p in beacons]
        votes = Counter((k[0] - p[0], k[1] - p[1], k[2] - p[2]) for k in known for p in rotated)
        off, n = votes.most_common(1)[0]
        if n >= 12:
            return off, {(p[0] + off[0], p[1] + off[1], p[2] + off[2]) for p in rotated}
    return None

scanners = []
for block in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n\n"):
    scanners.append([tuple(map(int, l.split(","))) for l in block.split("\n")[1:]])

placed = {0: (0, 0, 0)}
beacons = set(scanners[0])
pending = [0]
while pending:
    base = pending.pop()
    ref = scanners[base]
    for i in range(len(scanners)):
        if i in placed: continue
        res = align(ref, scanners[i])
        if res:
            off, world = res
            placed[i] = off
            scanners[i] = sorted(world)  # now expressed in scanner 0's frame
            beacons |= world
            pending.append(i)
print(len(beacons))
pos = list(placed.values())
print(max(sum(abs(a - b) for a, b in zip(p, q)) for p in pos for q in pos))
