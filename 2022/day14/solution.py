# Day 14: simulate falling sand on a grid; part 1 stops when sand falls past the lowest rock, part 2 adds a floor.
import sys

W = 1000
rocks = set()
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    if not line.strip(): continue
    pts = [tuple(map(int, p.split(","))) for p in line.split("->")]
    for (x1, y1), (x2, y2) in zip(pts, pts[1:]):
        for x in range(min(x1, x2), max(x1, x2) + 1):
            for y in range(min(y1, y2), max(y1, y2) + 1):
                rocks.add((x, y))
maxy = max(y for _, y in rocks)

def simulate(floor):
    blocked = set(rocks)
    count = 0
    path = [(500, 0)]
    while path:
        x, y = path[-1]
        if not floor and y > maxy: break
        for nx in (x, x - 1, x + 1):
            ny = y + 1
            if (nx, ny) not in blocked and not (floor and ny == maxy + 2):
                path.append((nx, ny))
                break
        else:
            blocked.add((x, y))
            count += 1
            path.pop()
    return count

print(simulate(False))
print(simulate(True))
