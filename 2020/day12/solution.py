# Day 12: ferry navigation. Part 1 moves/turns the ship; part 2 moves a waypoint that the ship follows on F.
import sys
cmds = [(l[0], int(l[1:])) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()]
DIR = {"N": (0, 1), "S": (0, -1), "E": (1, 0), "W": (-1, 0)}

def rotate(x, y, deg):  # rotate counter-clockwise by deg (multiple of 90)
    for _ in range((deg // 90) % 4):
        x, y = -y, x
    return x, y

x = y = 0
h = (1, 0)
for c, n in cmds:
    if c in DIR:
        x += DIR[c][0] * n; y += DIR[c][1] * n
    elif c == "L": h = rotate(*h, n)
    elif c == "R": h = rotate(*h, -n)
    else: x += h[0] * n; y += h[1] * n
print(abs(x) + abs(y))

x = y = 0
wx, wy = 10, 1
for c, n in cmds:
    if c in DIR:
        wx += DIR[c][0] * n; wy += DIR[c][1] * n
    elif c == "L": wx, wy = rotate(wx, wy, n)
    elif c == "R": wx, wy = rotate(wx, wy, -n)
    else: x += wx * n; y += wy * n
print(abs(x) + abs(y))
