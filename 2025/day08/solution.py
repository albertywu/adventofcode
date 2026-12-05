# Sort all pairs by distance, union-find: p1 = product of 3 largest circles after K links (K=10 for the 20-box example, else 1000);
# p2 = product of X coords of the pair whose link merges everything into one circuit.
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
pts = [tuple(map(int, l.split(","))) for l in open(path).read().split()]
n = len(pts)
K = 10 if n == 20 else 1000
pairs = sorted(
    (sum((a - b) ** 2 for a, b in zip(pts[i], pts[j])), i, j)
    for i in range(n) for j in range(i + 1, n)
)
parent = list(range(n))
size = [1] * n

def find(x):
    while parent[x] != x:
        parent[x] = parent[parent[x]]
        x = parent[x]
    return x

comps = n
p1 = p2 = None
for idx, (_, i, j) in enumerate(pairs):
    a, b = find(i), find(j)
    if a != b:
        if size[a] < size[b]:
            a, b = b, a
        parent[b] = a
        size[a] += size[b]
        comps -= 1
        if comps == 1:
            p2 = pts[i][0] * pts[j][0]
    if idx + 1 == K:
        top = sorted((size[r] for r in range(n) if find(r) == r), reverse=True)[:3]
        p1 = top[0] * top[1] * top[2]
    if p1 is not None and p2 is not None:
        break
print(p1)
print(p2)
