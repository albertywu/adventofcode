# Day 18: area of the dug loop = shoelace area + half the perimeter + 1 (Pick's theorem). Part 2 decodes steps from the hex colour.
import sys

def area(steps):
    x = y = 0; twice = 0; perim = 0
    for dx, dy, n in steps:
        nx, ny = x + dx * n, y + dy * n
        twice += x * ny - nx * y
        perim += n
        x, y = nx, ny
    return abs(twice) // 2 + perim // 2 + 1

D = {"R": (1, 0), "D": (0, 1), "L": (-1, 0), "U": (0, -1)}
HEX = [(1, 0), (0, 1), (-1, 0), (0, -1)]
s1, s2 = [], []
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n"):
    d, n, col = line.split()
    s1.append((*D[d], int(n)))
    col = col.strip("(#)")
    s2.append((*HEX[int(col[5])], int(col[:5], 16)))
print(area(s1))
print(area(s2))
