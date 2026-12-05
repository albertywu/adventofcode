# Day 16: Floyd-Warshall distances, then DFS over useful valves recording the best pressure per opened-set bitmask;
# part 2 is the best sum over two disjoint masks (me and the elephant).
import sys, re
from itertools import product

flow, adj = {}, {}
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    if not line.strip(): continue
    m = re.match(r"Valve (\w+) has flow rate=(\d+); tunnels? leads? to valves? (.*)", line)
    flow[m[1]] = int(m[2]); adj[m[1]] = m[3].strip().split(", ")
names = list(flow)
INF = 10 ** 9
d = {(a, b): (0 if a == b else 1 if b in adj[a] else INF) for a in names for b in names}
for k, i, j in product(names, repeat=3):
    if d[i, k] + d[k, j] < d[i, j]: d[i, j] = d[i, k] + d[k, j]
useful = [n for n in names if flow[n] > 0]
bit = {n: 1 << i for i, n in enumerate(useful)}

def best_per_mask(minutes):
    best = {}
    def dfs(pos, left, mask, pressure):
        if best.get(mask, -1) < pressure: best[mask] = pressure
        for n in useful:
            t = left - d[pos, n] - 1
            if not mask & bit[n] and t > 0:
                dfs(n, t, mask | bit[n], pressure + t * flow[n])
    dfs("AA", minutes, 0, 0)
    return best

print(max(best_per_mask(30).values()))
b = sorted(best_per_mask(26).items(), key=lambda kv: -kv[1])
ans = 0
for i, (m1, p1) in enumerate(b):
    if p1 * 2 < ans: break
    for m2, p2 in b[i + 1:]:
        if p1 + p2 <= ans: break
        if not m1 & m2: ans = p1 + p2
print(ans)
