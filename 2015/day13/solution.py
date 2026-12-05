# Seating: brute-force all circular permutations (first person fixed); part 2 adds a neutral "me".
import sys, re
from itertools import permutations

def best(people, h):
    first, rest = people[0], people[1:]
    top = None
    for p in permutations(rest):
        seq = (first,) + p
        s = sum(h.get((seq[i], seq[(i + 1) % len(seq)]), 0) + h.get((seq[(i + 1) % len(seq)], seq[i]), 0)
                for i in range(len(seq)))
        if top is None or s > top: top = s
    return top

h = {}
names = []
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    m = re.match(r"(\w+) would (gain|lose) (\d+) happiness units by sitting next to (\w+)\.", line)
    if not m: continue
    a, g, n, b = m.groups()
    h[(a, b)] = int(n) * (1 if g == "gain" else -1)
    if a not in names: names.append(a)
print(best(names, h))
print(best(names + ["me"], h))
