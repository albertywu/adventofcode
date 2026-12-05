# Count '@' cells with <4 neighbouring '@' (p1); p2 repeatedly removes them until stable.
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
g = [list(l) for l in open(path).read().split()]
H, W = len(g), len(g[0])

def removable():
    out = []
    for y in range(H):
        for x in range(W):
            if g[y][x] != "@":
                continue
            n = sum(0 <= y + dy < H and 0 <= x + dx < W and g[y + dy][x + dx] == "@"
                    for dy in (-1, 0, 1) for dx in (-1, 0, 1) if (dy, dx) != (0, 0))
            if n < 4:
                out.append((y, x))
    return out

first = removable()
print(len(first))
total, batch = 0, first
while batch:
    total += len(batch)
    for y, x in batch:
        g[y][x] = "."
    batch = removable()
print(total)
