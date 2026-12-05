# Day 25: find the 3-edge cut with unit-capacity max-flow (BFS augmenting paths) from a fixed source to every other node.
# A sink on the far side has max flow exactly 3; the residual-reachable set from the source is then one component. Part 2 is the free star.
import sys
from collections import deque

ids, edges = {}, []
def nid(name):
    return ids.setdefault(name, len(ids))
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n"):
    a, rest = line.split(": ")
    for b in rest.split():
        edges.append((nid(a), nid(b)))
n = len(ids)
adj = [[] for _ in range(n)]  # arc index lists; arcs come in pairs (i, i ^ 1)
to, cap = [], []
for a, b in edges:
    for u, v in ((a, b), (b, a)):
        adj[u].append(len(to)); to.append(v); cap.append(1)

def max_flow(s, t, limit):
    res = cap[:]
    flow = 0
    while flow < limit:
        prev = {s: -1}
        q = deque([s])
        while q and t not in prev:
            u = q.popleft()
            for e in adj[u]:
                if res[e] > 0 and to[e] not in prev:
                    prev[to[e]] = e; q.append(to[e])
        if t not in prev:
            return flow, set(prev)
        v = t
        while v != s:
            e = prev[v]; res[e] -= 1; res[e ^ 1] += 1; v = to[e ^ 1]
        flow += 1
    return flow, None

for t in range(1, n):
    flow, side = max_flow(0, t, 4)
    if flow == 3:
        print(len(side) * (n - len(side)))
        break
print("*")
