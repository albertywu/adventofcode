# Interpret the register instructions. Part 1: max register at the end; part 2: max value ever held.
import operator, sys
OPS = {">": operator.gt, "<": operator.lt, ">=": operator.ge, "<=": operator.le, "==": operator.eq, "!=": operator.ne}
reg = {}
peak = 0
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    t = line.split()
    if not t:
        continue
    r, op, amt, _, c, cmp, val = t
    reg.setdefault(r, 0)
    reg.setdefault(c, 0)
    if OPS[cmp](reg[c], int(val)):
        reg[r] += int(amt) * (1 if op == "inc" else -1)
        peak = max(peak, reg[r])
print(max(reg.values()))
print(peak)
