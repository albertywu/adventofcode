# Langton-style walk over a sparse dict of node states; part 1 has 2 states (10k bursts), part 2 has 4 (10M bursts).
import sys

path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
rows = [l.strip() for l in open(path) if l.strip()]
# states: 0 clean, 1 weakened, 2 infected, 3 flagged
start = {}
for y, row in enumerate(rows):
    for x, ch in enumerate(row):
        if ch == "#":
            start[(x, y)] = 2
cx, cy = len(rows[0]) // 2, len(rows) // 2

def run(bursts, part2):
    grid = dict(start)
    x, y, dx, dy = cx, cy, 0, -1
    infected = 0
    for _ in range(bursts):
        s = grid.get((x, y), 0)
        if s == 0:
            dx, dy = dy, -dx          # turn left
        elif s == 2:
            dx, dy = -dy, dx          # turn right
        elif s == 3:
            dx, dy = -dx, -dy         # reverse
        if part2:
            s = (s + 1) % 4
        else:
            s = 2 if s == 0 else 0
        if s == 2:
            infected += 1
        if s:
            grid[(x, y)] = s
        else:
            del grid[(x, y)]
        x += dx; y += dy
    return infected

print(run(10000, False))
print(run(10000000, True))
