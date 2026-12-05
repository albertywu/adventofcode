# Brute-force simulation over all plausible initial velocities (bounded by the target box).
import re, sys

x0, x1, y0, y1 = map(int, re.findall(r"-?\d+", open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read()))
best, count = None, 0
for vx0 in range(0, x1 + 1):
    for vy0 in range(y0, -y0 + 1):
        x = y = top = 0
        vx, vy = vx0, vy0
        while x <= x1 and y >= y0:
            x += vx; y += vy; top = max(top, y)
            vx -= (vx > 0); vy -= 1
            if x0 <= x <= x1 and y0 <= y <= y1:
                count += 1
                best = top if best is None else max(best, top)
                break
print(best)
print(count)
