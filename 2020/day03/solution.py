# Day 3: count trees hit on a horizontally repeating grid for each slope (right, down).
import sys
g = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()

def trees(dx, dy):
    return sum(g[y][(y // dy * dx) % len(g[0])] == "#" for y in range(0, len(g), dy))

print(trees(3, 1))
p = 1
for dx, dy in [(1, 1), (3, 1), (5, 1), (7, 1), (1, 2)]:
    p *= trees(dx, dy)
print(p)
