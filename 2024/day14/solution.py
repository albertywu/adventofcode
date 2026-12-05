# Part 1: advance 100 s with modular wrap and multiply quadrant counts.
# Part 2: the tree appears at the first second when every robot stands on its own tile.
import re, sys

path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
robots = [tuple(map(int, re.findall(r"-?\d+", l))) for l in open(path) if l.strip()]
W, H = (11, 7) if len(robots) == 12 else (101, 103)

def at(t):
    return [((x + vx * t) % W, (y + vy * t) % H) for x, y, vx, vy in robots]

q = [0] * 4
for x, y in at(100):
    if x != W // 2 and y != H // 2:
        q[(x > W // 2) * 2 + (y > H // 2)] += 1
print(q[0] * q[1] * q[2] * q[3])

t = 1
while len(set(at(t))) != len(robots):
    t += 1
    if t > W * H:
        t = -1
        break
print(t)
