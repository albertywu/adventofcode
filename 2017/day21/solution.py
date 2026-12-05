# Store every rotation/flip of each rule in a dict; enhance the grid block by block (5 and 18 iterations).
import sys

path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"

def rot(g):
    return tuple("".join(g[len(g) - 1 - c][r] for c in range(len(g))) for r in range(len(g)))

def variants(g):
    for _ in range(4):
        yield g
        yield tuple(row[::-1] for row in g)
        g = rot(g)

rules = {}
for line in open(path):
    if "=>" not in line:
        continue
    a, b = line.strip().split(" => ")
    out = tuple(b.split("/"))
    for v in variants(tuple(a.split("/"))):
        rules[v] = out

def run(iters):
    g = (".#.", "..#", "###")
    for _ in range(iters):
        n = len(g)
        k = 2 if n % 2 == 0 else 3
        new = []
        for r in range(0, n, k):
            blocks = [rules[tuple(g[r + i][c:c + k] for i in range(k))] for c in range(0, n, k)]
            for i in range(k + 1):
                new.append("".join(b[i] for b in blocks))
        g = tuple(new)
    return sum(row.count("#") for row in g)

print(run(5))
print(run(18))
