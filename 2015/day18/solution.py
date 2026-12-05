# Game of life on the grid for 100 steps; part 2 forces the four corners to stay on.
import sys
grid0 = [l.strip() for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()]
H, W = len(grid0), len(grid0[0])

def run(stuck):
    g = [[c == "#" for c in row] for row in grid0]
    def pin():
        if stuck:
            for y in (0, H - 1):
                for x in (0, W - 1): g[y][x] = True
    pin()
    for _ in range(100):
        n = [[False] * W for _ in range(H)]
        for y in range(H):
            for x in range(W):
                c = sum(g[j][i] for j in range(max(0, y - 1), min(H, y + 2))
                        for i in range(max(0, x - 1), min(W, x + 2))) - g[y][x]
                n[y][x] = c == 3 or (g[y][x] and c == 2)
        g = n
        pin()
    return sum(map(sum, g))

print(run(False))
print(run(True))
