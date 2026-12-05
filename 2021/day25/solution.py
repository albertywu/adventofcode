# Simulate: all east-facing move simultaneously (with wrap), then all south-facing; stop at the first step with no move.
import sys

grid = [list(l) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()]
h, w = len(grid), len(grid[0])
steps = 0
while True:
    steps += 1
    moved = False
    for ch, dy, dx in ((">", 0, 1), ("v", 1, 0)):
        movers = [(y, x) for y in range(h) for x in range(w)
                  if grid[y][x] == ch and grid[(y + dy) % h][(x + dx) % w] == "."]
        for y, x in movers:
            grid[y][x] = "."
            grid[(y + dy) % h][(x + dx) % w] = ch
        moved = moved or bool(movers)
    if not moved: break
print(steps)
print("*")
