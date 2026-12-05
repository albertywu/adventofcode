# Walk the turns on a grid; part 2 records every visited block and stops at the first repeat.
import sys
toks = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().replace(",", " ").split()
x = y = 0; dx, dy = 0, 1
seen = {(0, 0)}; second = None
for t in toks:
    dx, dy = (-dy, dx) if t[0] == "L" else (dy, -dx)
    for _ in range(int(t[1:])):
        x += dx; y += dy
        if second is None:
            if (x, y) in seen: second = abs(x) + abs(y)
            seen.add((x, y))
print(abs(x) + abs(y))
print(second)
