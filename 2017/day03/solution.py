# Walk the spiral square by square. Part 1: Manhattan distance of square n. Part 2: neighbour-sum values until > n.
import sys
n = int(open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read())

def spiral():
    """Yield (x, y) for squares 1, 2, 3, ... of the spiral."""
    x = y = 0
    dx, dy = 1, 0
    seen = {(0, 0)}
    yield x, y
    while True:
        x, y = x + dx, y + dy
        seen.add((x, y))
        yield x, y
        ldx, ldy = -dy, dx  # turn left if that square is free
        if (x + ldx, y + ldy) not in seen:
            dx, dy = ldx, ldy

p1 = None
vals = {}
p2 = None
for i, (x, y) in enumerate(spiral(), 1):
    if i == n:
        p1 = abs(x) + abs(y)
    if i == 1:
        v = 1
    else:
        v = sum(vals.get((x + a, y + b), 0) for a in (-1, 0, 1) for b in (-1, 0, 1))
    vals[(x, y)] = v
    if p2 is None and v > n:
        p2 = v
    if p1 is not None and p2 is not None:
        break
print(p1)
print(p2)
