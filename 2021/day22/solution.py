# Signed cuboids: each new cuboid cancels its overlap with every existing one (inclusion-exclusion), then adds itself if "on".
import re, sys

def run(steps):
    cubes = []  # (sign, box) with box = (x0, x1, y0, y1, z0, z1), inclusive
    for on, box in steps:
        new = []
        for sign, c in cubes:
            lo = [max(box[i], c[i]) for i in (0, 2, 4)]
            hi = [min(box[i], c[i]) for i in (1, 3, 5)]
            if all(l <= h for l, h in zip(lo, hi)):
                new.append((-sign, (lo[0], hi[0], lo[1], hi[1], lo[2], hi[2])))
        if on: new.append((1, box))
        cubes += new
    return sum(s * (b[1] - b[0] + 1) * (b[3] - b[2] + 1) * (b[5] - b[4] + 1) for s, b in cubes)

steps = []
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n"):
    steps.append((line.startswith("on"), tuple(map(int, re.findall(r"-?\d+", line)))))
init = []
for on, b in steps:
    c = tuple(max(-50, v) if i % 2 == 0 else min(50, v) for i, v in enumerate(b))
    if c[0] <= c[1] and c[2] <= c[3] and c[4] <= c[5]: init.append((on, c))
print(run(init))
print(run(steps))
