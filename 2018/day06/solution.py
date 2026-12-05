# Brute force the bounding box: nearest-point ownership (border owners are infinite) and total-distance region.
import sys
pts = [tuple(map(int, l.split(","))) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()]
limit = 10000 if len(pts) > 10 else 32  # the puzzle example uses 32
x0, x1 = min(p[0] for p in pts), max(p[0] for p in pts)
y0, y1 = min(p[1] for p in pts), max(p[1] for p in pts)
area = [0] * len(pts)
infinite = set()
region = 0
margin = limit // len(pts) + 1  # the safe region can poke this far outside the box
for y in range(y0 - margin, y1 + margin + 1):
    for x in range(x0 - margin, x1 + margin + 1):
        ds = [abs(x - px) + abs(y - py) for px, py in pts]
        if sum(ds) < limit:
            region += 1
        if x0 <= x <= x1 and y0 <= y <= y1:
            m = min(ds)
            if ds.count(m) == 1:
                i = ds.index(m)
                area[i] += 1
                if x in (x0, x1) or y in (y0, y1):
                    infinite.add(i)
print(max(a for i, a in enumerate(area) if i not in infinite))
print(region)
