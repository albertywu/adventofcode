# Day 6: 1000x1000 grid; part 1 on/off/toggle booleans, part 2 brightness (+1, -1 floored at 0, +2).
import re, sys

on = [[False] * 1000 for _ in range(1000)]
bright = [[0] * 1000 for _ in range(1000)]
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    m = re.match(r"(turn on|turn off|toggle) (\d+),(\d+) through (\d+),(\d+)", line)
    if not m:
        continue
    cmd, x1, y1, x2, y2 = m.group(1), *map(int, m.groups()[1:])
    for x in range(x1, x2 + 1):
        for y in range(y1, y2 + 1):
            if cmd == "turn on":
                on[x][y] = True
                bright[x][y] += 1
            elif cmd == "turn off":
                on[x][y] = False
                bright[x][y] = max(0, bright[x][y] - 1)
            else:
                on[x][y] = not on[x][y]
                bright[x][y] += 2
print(sum(map(sum, on)))
print(sum(map(sum, bright)))
