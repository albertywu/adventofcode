# Part 1: low points are cells lower than all 4 neighbours (risk = height+1). Part 2: flood-fill basins (regions
# separated by 9s) and multiply the three largest sizes.
import sys
g = [[int(c) for c in l] for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()]
H, W = len(g), len(g[0])

def nbrs(r, c):
    for dr, dc in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        if 0 <= r + dr < H and 0 <= c + dc < W:
            yield r + dr, c + dc

p1 = 0
for r in range(H):
    for c in range(W):
        if all(g[r][c] < g[a][b] for a, b in nbrs(r, c)):
            p1 += g[r][c] + 1
print(p1)

seen = set()
sizes = []
for r in range(H):
    for c in range(W):
        if g[r][c] == 9 or (r, c) in seen:
            continue
        seen.add((r, c))
        stack, n = [(r, c)], 0
        while stack:
            cur = stack.pop()
            n += 1
            for a, b in nbrs(*cur):
                if g[a][b] != 9 and (a, b) not in seen:
                    seen.add((a, b))
                    stack.append((a, b))
        sizes.append(n)
sizes.sort(reverse=True)
print(sizes[0] * sizes[1] * sizes[2])
