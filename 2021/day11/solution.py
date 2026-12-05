# Simulate steps: +1 everywhere, cascade flashes (each flash adds 1 to its 8 neighbours), reset flashed cells to 0.
# Part 1: flashes in the first 100 steps. Part 2: first step on which all cells flash.
import sys
g = [[int(c) for c in l] for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()]
H, W = len(g), len(g[0])

def step():
    stack = []
    for r in range(H):
        for c in range(W):
            g[r][c] += 1
            if g[r][c] == 10:
                stack.append((r, c))
    flashed = 0
    while stack:
        r, c = stack.pop()
        flashed += 1
        for dr in (-1, 0, 1):
            for dc in (-1, 0, 1):
                a, b = r + dr, c + dc
                if (dr or dc) and 0 <= a < H and 0 <= b < W:
                    g[a][b] += 1
                    if g[a][b] == 10:
                        stack.append((a, b))
    for r in range(H):
        for c in range(W):
            if g[r][c] > 9:
                g[r][c] = 0
    return flashed

total, n, first_all = 0, 0, None
while first_all is None or n < 100:
    n += 1
    f = step()
    if n <= 100:
        total += f
    if f == H * W and first_all is None:
        first_all = n
print(total)
print(first_all)
