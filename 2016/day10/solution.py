# Simulate bots: hand out chips, any bot holding two chips fires per its low/high rule until none can.
import sys, re
lines = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().splitlines()
chips, rules, out = {}, {}, {}
for l in lines:
    n = re.findall(r"\d+", l)
    if l.startswith("value"):
        chips.setdefault(int(n[1]), []).append(int(n[0]))
    else:
        w = l.split()
        rules[int(n[0])] = ((w[5], int(n[1])), (w[10], int(n[2])))
p1 = None
stack = [b for b, c in chips.items() if len(c) == 2]
def give(kind, i, v):
    if kind == "output":
        out[i] = v
    else:
        chips.setdefault(i, []).append(v)
        if len(chips[i]) == 2:
            stack.append(i)
while stack:
    b = stack.pop()
    lo, hi = sorted(chips[b]); chips[b] = []
    if (lo, hi) == (17, 61): p1 = b
    (lk, li), (hk, hi_i) = rules[b]
    give(lk, li, lo); give(hk, hi_i, hi)
print(p1)
print(out[0] * out[1] * out[2])
