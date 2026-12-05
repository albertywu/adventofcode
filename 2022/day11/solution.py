# Monkey business: simulate item throwing. p1: 20 rounds with worry // 3; p2: 10000 rounds, worry kept mod the product of all divisors.
import re
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
monkeys = []
for block in open(path).read().strip().split("\n\n"):
    lines = block.split("\n")
    items = list(map(int, re.findall(r"\d+", lines[1])))
    op, arg = lines[2].split("=")[1].split()[1:]
    div, t, f = (int(re.findall(r"\d+", l)[0]) for l in lines[3:6])
    monkeys.append((items, op, arg, div, t, f))
MOD = 1
for m in monkeys:
    MOD *= m[3]

def run(rounds, relief):
    items = [m[0][:] for m in monkeys]
    count = [0] * len(monkeys)
    for _ in range(rounds):
        for i, (_, op, arg, div, t, f) in enumerate(monkeys):
            for w in items[i]:
                v = w if arg == "old" else int(arg)
                w = w * v if op == "*" else w + v
                w = w // 3 if relief else w % MOD
                items[t if w % div == 0 else f].append(w)
            count[i] += len(items[i])
            items[i] = []
    count.sort()
    return count[-1] * count[-2]

print(run(20, True))
print(run(10000, False))
