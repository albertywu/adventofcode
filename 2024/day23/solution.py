# Part 1: count triangles containing a node starting with 't'. Part 2: maximum clique via Bron-Kerbosch with pivoting.
import sys
adj = {}
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split():
    a, b = line.split("-")
    adj.setdefault(a, set()).add(b)
    adj.setdefault(b, set()).add(a)

tri = set()
for a in adj:
    for b in adj[a]:
        for c in adj[a] & adj[b]:
            tri.add(frozenset((a, b, c)))
print(sum(any(n.startswith("t") for n in t) for t in tri))

best = []
def bk(r, p, x):
    global best
    if not p and not x:
        if len(r) > len(best):
            best = r
        return
    u = max(p | x, key=lambda v: len(adj[v] & p))
    for v in list(p - adj[u]):
        bk(r + [v], p & adj[v], x & adj[v])
        p = p - {v}
        x = x | {v}
bk([], set(adj), set())
print(",".join(sorted(best)))
