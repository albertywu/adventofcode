# Walk the single path to get each track cell's distance; a cheat of length d<=L from a to b saves dist[b]-dist[a]-d.
import sys
g = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
H, W = len(g), len(g[0])
for r in range(H):
    for c in range(W):
        if g[r][c] == 'S': s = (r, c)
dist = {s: 0}
q = [s]
for r, c in q:
    for dr, dc in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        n = (r + dr, c + dc)
        if g[n[0]][n[1]] != '#' and n not in dist:
            dist[n] = dist[(r, c)] + 1
            q.append(n)

def count(L, need=100):
    offs = [(dr, dc, abs(dr) + abs(dc)) for dr in range(-L, L + 1) for dc in range(-L, L + 1) if 2 <= abs(dr) + abs(dc) <= L]
    t = 0
    for (r, c), d in dist.items():
        for dr, dc, m in offs:
            e = dist.get((r + dr, c + dc))
            if e is not None and e - d - m >= need:
                t += 1
    return t

print(count(2))
print(count(20))
