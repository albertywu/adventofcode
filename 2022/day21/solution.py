# Day 21: evaluate the monkey expression tree; for part 2 find the branch of root that depends on "humn" and invert
# each operation on the way down to solve for humn.
import sys

monkeys = {}
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    if not line.strip(): continue
    name, expr = line.strip().split(": ")
    t = expr.split()
    monkeys[name] = int(t[0]) if len(t) == 1 else (t[0], t[1], t[2])

def ev(n):
    m = monkeys[n]
    if isinstance(m, int): return m
    a, op, b = ev(m[0]), m[1], ev(m[2])
    return a + b if op == "+" else a - b if op == "-" else a * b if op == "*" else a // b

def has_humn(n):
    if n == "humn": return True
    m = monkeys[n]
    return not isinstance(m, int) and (has_humn(m[0]) or has_humn(m[2]))

def solve(n, target):
    if n == "humn": return target
    l, op, r = monkeys[n]
    if has_humn(l):
        v = ev(r)  # target = l op v
        want = target - v if op == "+" else target + v if op == "-" else target // v if op == "*" else target * v
        return solve(l, want)
    v = ev(l)  # target = v op r
    want = target - v if op == "+" else v - target if op == "-" else target // v if op == "*" else v // target
    return solve(r, want)

print(ev("root"))
l, _, r = monkeys["root"]
print(solve(l, ev(r)) if has_humn(l) else solve(r, ev(l)))
