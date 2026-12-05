# Parent map; part 1 sums depths, part 2 is the tree distance between YOU's and SAN's parents.
import sys
parent = {}
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split():
    a, b = line.split(")")
    parent[b] = a

def ancestors(x):
    out = []
    while x in parent:
        x = parent[x]
        out.append(x)
    return out

print(sum(len(ancestors(x)) for x in parent))
you = {a: i for i, a in enumerate(ancestors("YOU"))}
for j, a in enumerate(ancestors("SAN")):
    if a in you:
        print(you[a] + j)
        break
