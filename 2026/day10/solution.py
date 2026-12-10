"""Each robot lives in its own walled-off section of the region, with its own shelter.
Part 1: robots move independently, so the answer per region is a min-cost assignment of
robots to shelters by maze distance (bitmask DP).
Part 2: one broadcast moves every robot, so search the joint state (one cell per robot)
with A*. The heuristic is the largest exact broadcast distance of any 3 robots (or all
of them, if fewer): a reverse BFS over those robots' joint states. It never
overestimates, because the full group needs at least as many instructions as any subset."""
import heapq
import sys
from collections import deque
from itertools import combinations

DIRS = [(-1, 0), (1, 0), (0, -1), (0, 1)]
SUBSET = 3


def bfs(g, start):
    dist = {start: 0}
    q = deque([start])
    while q:
        r, c = q.popleft()
        for dr, dc in DIRS:
            n = (r + dr, c + dc)
            if 0 <= n[0] < len(g) and 0 <= n[1] < len(g[0]) and g[n[0]][n[1]] != "#" and n not in dist:
                dist[n] = dist[(r, c)] + 1
                q.append(n)
    return dist


def find(g, ch):
    return [(r, c) for r, row in enumerate(g) for c, x in enumerate(row) if x == ch]


def assignment_cost(g):
    """Fewest single-robot instructions: min-cost robot -> shelter assignment."""
    robots, shelters = find(g, "@"), find(g, "S")
    d = [[bfs(g, rb).get(s) for s in shelters] for rb in robots]
    dp = {0: 0}
    for row in d:
        nxt = {}
        for mask, v in dp.items():
            for j, dj in enumerate(row):
                if dj is not None and not mask >> j & 1:
                    m = mask | 1 << j
                    nxt[m] = min(nxt.get(m, v + dj), v + dj)
        dp = nxt
    return min(dp.values())


def sections(g):
    """Per robot: (start cell, transitions[cell][dir], shelter cell, cell count), cells numbered per section."""
    out = []
    for rb in find(g, "@"):
        cells = sorted(bfs(g, rb))
        idx = {p: i for i, p in enumerate(cells)}
        trans = [[idx.get((r + dr, c + dc), i) for dr, dc in DIRS] for i, (r, c) in enumerate(cells)]
        shelters = [idx[p] for p in cells if g[p[0]][p[1]] == "S"]
        if len(shelters) != 1:
            raise ValueError("expected one shelter per robot section")
        out.append((idx[rb], trans, shelters[0], len(cells)))
    return out


def encode(values, sizes):
    v = 0
    for x, s in zip(values, sizes):
        v = v * s + x
    return v


def subset_table(secs, sub):
    """Exact broadcast distance to the goal for every joint state of the robots in sub."""
    sizes = [secs[k][3] for k in sub]
    n = 1
    for s in sizes:
        n *= s
    preds = [[] for _ in range(n)]
    for v in range(n):
        state, rest = [], v
        for s in reversed(sizes):
            state.append(rest % s)
            rest //= s
        state.reverse()
        for d in range(4):
            preds[encode([secs[k][1][x][d] for k, x in zip(sub, state)], sizes)].append(v)
    dist = [-1] * n
    goal = encode([secs[k][2] for k in sub], sizes)
    dist[goal] = 0
    q = [goal]
    for v in q:
        for u in preds[v]:
            if dist[u] < 0:
                dist[u] = dist[v] + 1
                q.append(u)
    return sub, sizes, dist


def broadcast_cost(g):
    """Fewest broadcast instructions: A* over joint robot positions."""
    secs = sections(g)
    k = len(secs)
    sizes = [s[3] for s in secs]
    total = 1
    for s in sizes:
        total *= s
    assert total < 2 ** 63, "joint state does not fit in 64 bits"
    tables = [subset_table(secs, sub) for sub in combinations(range(k), min(SUBSET, k))]
    unreachable = 1 << 30

    def h(state):
        best = 0
        for sub, ssizes, dist in tables:
            d = dist[encode([state[i] for i in sub], ssizes)]
            best = max(best, d if d >= 0 else unreachable)
        return best

    start = tuple(s[0] for s in secs)
    goal = tuple(s[2] for s in secs)
    best_g = {encode(start, sizes): 0}
    pq = [(h(start), 0, start)]
    while pq:
        _, gc, state = heapq.heappop(pq)
        if best_g[encode(state, sizes)] != gc:
            continue
        if state == goal:
            return gc
        for d in range(4):
            nxt = tuple(secs[i][1][state[i]][d] for i in range(k))
            key = encode(nxt, sizes)
            if gc + 1 < best_g.get(key, unreachable):
                best_g[key] = gc + 1
                heapq.heappush(pq, (gc + 1 + h(nxt), gc + 1, nxt))
    raise ValueError("robots can never all be sheltered")


def main():
    text = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read()
    regions = [r.splitlines() for r in text.strip().split("\n\n")]
    p1 = p2 = 1
    for g in regions:
        p1 *= assignment_cost(g)
        p2 *= broadcast_cost(g)
    print(p1)
    print(p2)


main()
