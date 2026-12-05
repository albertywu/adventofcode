# Day 22: drop bricks in z order onto a height map, record who supports whom. Part 1: bricks nobody depends on solely; part 2: chain-reaction size per brick.
import sys

bricks = []
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n"):
    a, b = line.split("~")
    x1, y1, z1 = map(int, a.split(",")); x2, y2, z2 = map(int, b.split(","))
    bricks.append((min(z1, z2), max(z1, z2), min(x1, x2), max(x1, x2), min(y1, y2), max(y1, y2)))
bricks.sort()

top = {}  # (x, y) -> (height, brick index)
below = [set() for _ in bricks]
above = [set() for _ in bricks]
for i, (z1, z2, xa, xb, ya, yb) in enumerate(bricks):
    cells = [(x, y) for x in range(xa, xb + 1) for y in range(ya, yb + 1)]
    rest = max((top.get(c, (0, -1))[0] for c in cells))
    for c in cells:
        h, j = top.get(c, (0, -1))
        if h == rest and j >= 0:
            below[i].add(j); above[j].add(i)
        top[c] = (rest + z2 - z1 + 1, i)

print(sum(all(len(below[j]) > 1 for j in above[i]) for i in range(len(bricks))))

total = 0
for i in range(len(bricks)):
    fallen = {i}
    queue = [i]
    while queue:
        cur = queue.pop()
        for j in above[cur]:
            if j not in fallen and below[j] <= fallen:
                fallen.add(j); queue.append(j)
    total += len(fallen) - 1
print(total)
