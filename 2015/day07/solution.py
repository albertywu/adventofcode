# Day 7: memoized recursive evaluation of the wire graph; part 2 overrides wire b with part 1's a.
import sys

rules = {}
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    if line.strip():
        expr, out = line.strip().split(" -> ")
        rules[out] = expr.split()

def solve(overrides):
    cache = dict(overrides)

    def val(x):
        if x.isdigit():
            return int(x)
        if x in cache:
            return cache[x]
        t = rules[x]
        if len(t) == 1:
            r = val(t[0])
        elif len(t) == 2:
            r = ~val(t[1]) & 0xFFFF
        else:
            a, op, b = val(t[0]), t[1], val(t[2])
            r = {"AND": a & b, "OR": a | b, "LSHIFT": (a << b) & 0xFFFF, "RSHIFT": a >> b}[op]
        cache[x] = r
        return r

    return val("a")

sys.setrecursionlimit(10000)
a = solve({})
print(a)
print(solve({"b": a}))
