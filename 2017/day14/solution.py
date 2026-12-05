# Build the 128x128 grid from knot hashes (rows keyed "key-N"), count set bits, then count 4-connected regions by flood fill.
import sys

def knot_hash(s):
    lengths = [ord(c) for c in s] + [17, 31, 73, 47, 23]
    lst = list(range(256))
    pos = skip = 0
    for _ in range(64):
        for ln in lengths:
            idx = [(pos + i) % 256 for i in range(ln)]
            vals = [lst[i] for i in idx][::-1]
            for i, v in zip(idx, vals):
                lst[i] = v
            pos = (pos + ln + skip) % 256
            skip += 1
    out = []
    for b in range(16):
        x = 0
        for v in lst[b * 16:(b + 1) * 16]:
            x ^= v
        out.append(x)
    return out

path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
key = open(path).read().strip()
grid = []
for r in range(128):
    bits = "".join(format(b, "08b") for b in knot_hash(f"{key}-{r}"))
    grid.append([c == "1" for c in bits])
p1 = sum(sum(row) for row in grid)
regions = 0
for r in range(128):
    for c in range(128):
        if grid[r][c]:
            regions += 1
            stack = [(r, c)]
            grid[r][c] = False
            while stack:
                y, x = stack.pop()
                for ny, nx in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
                    if 0 <= ny < 128 and 0 <= nx < 128 and grid[ny][nx]:
                        grid[ny][nx] = False
                        stack.append((ny, nx))
print(p1)
print(regions)
