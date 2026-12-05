# Day 8: follow L/R instructions through a node graph. Part 2: each ghost's cycle length to a Z node; answer = LCM.
import sys
from math import lcm
ins, rest = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n\n")
g = {}
for l in rest.splitlines():
    a, b = l.split(" = ")
    g[a] = b.strip("()").split(", ")
def steps(node, done):
    n = 0
    while not done(node):
        node = g[node]["LR".index(ins[n % len(ins)])]
        n += 1
    return n
print(steps("AAA", lambda x: x == "ZZZ") if "AAA" in g else 0)
print(lcm(*[steps(s, lambda x: x.endswith("Z")) for s in g if s.endswith("A")]))
