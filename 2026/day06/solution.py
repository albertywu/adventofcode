import sys
from collections import deque


def parse(path):
    adj = {}
    for line in open(path).read().split():
        a, rest = line.split("-")
        a = int(a)
        adj.setdefault(a, set())
        for b in rest.split(","):
            b = int(b)
            adj[a].add(b)
            adj.setdefault(b, set()).add(a)
    return adj


def bfs(adj, s):
    d = {s: 0}
    q = deque([s])
    while q:
        u = q.popleft()
        for v in adj[u]:
            if v not in d:
                d[v] = d[u] + 1
                q.append(v)
    return d


def layout(adj):
    """Map each light to (row, col) by distances from two corners on one side."""
    n = int(round(len(adj) ** 0.5))
    corners = sorted(k for k, v in adj.items() if len(v) == 2)
    c0 = corners[0]
    d0 = bfs(adj, c0)
    c1 = next(c for c in corners if d0[c] == n - 1)
    d1 = bfs(adj, c1)
    pos = {}
    for k in adj:
        r = (d0[k] + d1[k] - (n - 1)) // 2
        pos[k] = (r, d0[k] - r)
    return n, pos


# Part 2 anchors (light ID -> x,y) and the light to locate; argv[2:6] override them.
ANCHORS = [(1, 47, 30), (2, 29, 59), (3, 56, 35)]
TARGET = 2026

# The 8 rotations/flips of the grid as (row, col) -> (x, y) linear maps.
ORIENTS = [(a, b, c, d) for a, b, c, d in
           [(1, 0, 0, 1), (0, 1, 1, 0), (-1, 0, 0, 1), (0, -1, 1, 0),
            (1, 0, 0, -1), (0, 1, -1, 0), (-1, 0, 0, -1), (0, -1, -1, 0)]]


def place(pos, anchors, target):
    for a, b, c, d in ORIENTS:
        def f(p):
            return a * p[0] + b * p[1], c * p[0] + d * p[1]
        i0, x0, y0 = anchors[0]
        fx, fy = f(pos[i0])
        tx, ty = x0 - fx, y0 - fy
        if all(f(pos[i])[0] + tx == x and f(pos[i])[1] + ty == y for i, x, y in anchors):
            x, y = f(pos[target])
            return "%d,%d" % (x + tx, y + ty)
    raise ValueError("no orientation fits the anchors")


def main():
    adj = parse(sys.argv[1] if len(sys.argv) > 1 else "input.txt")
    anchors, target = ANCHORS, TARGET
    if len(sys.argv) >= 6:
        anchors = [(i + 1,) + tuple(map(int, sys.argv[2 + i].split(","))) for i in range(3)]
        target = int(sys.argv[5])
    n, pos = layout(adj)
    grid = {p: k for k, p in pos.items()}
    print(grid[(n // 2, n // 2)])
    print(place(pos, anchors, target))


main()
