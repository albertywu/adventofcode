# Enhance on a grid that grows by 1 each step; the infinite background is tracked (it flips if rule[0] is '#').
import sys

def step(grid, rule, bg):
    h, w = len(grid), len(grid[0])
    def at(y, x): return grid[y][x] if 0 <= y < h and 0 <= x < w else bg
    out = []
    for y in range(-1, h + 1):
        row = []
        for x in range(-1, w + 1):
            idx = 0
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    idx = idx * 2 + at(y + dy, x + dx)
            row.append(rule[idx])
        out.append(row)
    return out, rule[511 if bg else 0]

head, body = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n\n")
rule = [int(c == "#") for c in head.replace("\n", "")]
grid = [[int(c == "#") for c in l] for l in body.split("\n")]
bg = 0
for i in range(1, 51):
    grid, bg = step(grid, rule, bg)
    if i in (2, 50): print(sum(map(sum, grid)))
