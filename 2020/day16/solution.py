# Part 1: sum values valid for no rule. Part 2: per-column candidate rules, resolved by repeated elimination.
import sys, re
sec = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n\n")
rules = []
for l in sec[0].split("\n"):
    name, rest = l.split(": ")
    a, b, c, d = map(int, re.findall(r"\d+", rest))
    rules.append((name, a, b, c, d))
ok = lambda r, v: r[1] <= v <= r[2] or r[3] <= v <= r[4]
mine = list(map(int, sec[1].split("\n")[1].split(",")))
near = [list(map(int, l.split(","))) for l in sec[2].split("\n")[1:]]
err = 0
valid = []
for t in near:
    bad = [v for v in t if not any(ok(r, v) for r in rules)]
    err += sum(bad)
    if not bad:
        valid.append(t)
print(err)
n = len(rules)
cand = [{i for i, r in enumerate(rules) if all(ok(r, t[c]) for t in valid)} for c in range(n)]
assign = {}
while len(assign) < n:
    c = next(c for c in range(n) if len(cand[c]) == 1 and c not in assign)
    r = next(iter(cand[c]))
    assign[c] = r
    for o in range(n):
        if o != c:
            cand[o].discard(r)
prod = 1
for c, r in assign.items():
    if rules[r][0].startswith("departure"):
        prod *= mine[c]
print(prod)
