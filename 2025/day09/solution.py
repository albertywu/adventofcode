# Part 1: max rectangle over all red pairs. Part 2: compress coordinates (breakpoints at v and v+1, so every
# cell is uniformly green or not), classify each cell by its corner tile (on the loop, or inside by ray casting),
# prefix-sum the non-green cells; a rectangle is valid iff it covers zero of them.
import sys

pts = [tuple(map(int, l.split(','))) for l in open(sys.argv[1] if len(sys.argv) > 1 else 'input.txt') if l.strip()]
n = len(pts)
xs = sorted({p[0] + d for p in pts for d in (0, 1)})
ys = sorted({p[1] + d for p in pts for d in (0, 1)})
xi = {v: i for i, v in enumerate(xs)}
yi = {v: i for i, v in enumerate(ys)}
W, H = len(xs) - 1, len(ys) - 1  # cell (cx, cy) covers tiles [xs[cx], xs[cx+1]) x [ys[cy], ys[cy+1])

green = [[False] * W for _ in range(H)]
vert = []  # vertical edges (x, y0, y1) for ray casting
for k in range(n):
    (ax, ay), (bx, by) = pts[k], pts[(k + 1) % n]
    x0, x1 = sorted((ax, bx)); y0, y1 = sorted((ay, by))
    if ax == bx:
        vert.append((ax, y0, y1))
    for cy in range(yi[y0], yi[y1 + 1]):
        for cx in range(xi[x0], xi[x1 + 1]):
            green[cy][cx] = True
for cy in range(H):
    py = ys[cy]
    # x positions of vertical edges crossing row py (half-open in y), sorted; parity toggles inside/outside
    cross = sorted(x for x, y0, y1 in vert if y0 <= py < y1)
    k, inside = 0, False
    for cx in range(W):
        px = xs[cx]
        while k < len(cross) and cross[k] < px:
            inside = not inside
            k += 1
        if inside:
            green[cy][cx] = True

pre = [[0] * (W + 1) for _ in range(H + 1)]
for y in range(H):
    for x in range(W):
        pre[y + 1][x + 1] = pre[y][x + 1] + pre[y + 1][x] - pre[y][x] + (not green[y][x])

def bad(x0, x1, y0, y1):
    a, b, c, d = xi[x0], xi[x1 + 1], yi[y0], yi[y1 + 1]
    return pre[d][b] - pre[c][b] - pre[d][a] + pre[c][a]

p1 = p2 = 0
for i in range(n):
    for j in range(i + 1, n):
        x0, x1 = sorted((pts[i][0], pts[j][0])); y0, y1 = sorted((pts[i][1], pts[j][1]))
        a = (x1 - x0 + 1) * (y1 - y0 + 1)
        p1 = max(p1, a)
        if a > p2 and bad(x0, x1, y0, y1) == 0:
            p2 = a
print(p1)
print(p2)
