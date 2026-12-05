# Day 7: bag containment graph; part 1 counts ancestors of "shiny gold", part 2 counts bags inside it (memoised DFS).
import re, sys
from functools import cache
rules = {}
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    if not line.strip():
        continue
    outer = line.split(" bags contain")[0]
    rules[outer] = [(int(n), c) for n, c in re.findall(r"(\d+) (\w+ \w+) bag", line)]

@cache
def holds_gold(c):
    return any(k == "shiny gold" or holds_gold(k) for _, k in rules[c])

@cache
def inside(c):
    return sum(n * (1 + inside(k)) for n, k in rules[c])

print(sum(holds_gold(c) for c in rules))
print(inside("shiny gold"))
