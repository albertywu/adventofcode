# Simulate gates by memoised evaluation. Part 2: find wires violating ripple-carry adder rules.
import sys

def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
    top, bot = open(path).read().strip().split("\n\n")
    vals = {}
    for l in top.splitlines():
        k, v = l.split(": ")
        vals[k] = int(v)
    gates = []
    for l in bot.splitlines():
        a, op, b, _, c = l.split()
        gates.append((a, op, b, c))
    by_out = {c: (a, op, b) for a, op, b, c in gates}

    def ev(w):
        if w not in vals:
            a, op, b = by_out[w]
            x, y = ev(a), ev(b)
            vals[w] = x & y if op == "AND" else x | y if op == "OR" else x ^ y
        return vals[w]

    zs = sorted(w for w in by_out if w[0] == "z")
    print(sum(ev(z) << int(z[1:]) for z in zs))

    last = zs[-1]
    xy = lambda w: w[0] in "xy"
    first = lambda a, b: {a, b} == {"x00", "y00"}
    bad = set()
    for a, op, b, c in gates:
        users = [g[1] for g in gates if c in (g[0], g[2])]
        if c[0] == "z" and c != last and op != "XOR":
            bad.add(c)
        if op == "XOR" and not xy(a) and c[0] != "z":
            bad.add(c)
        if op == "XOR" and xy(a) and not first(a, b) and "XOR" not in users:
            bad.add(c)
        if op == "AND" and not first(a, b) and "OR" not in users:
            bad.add(c)
    if by_out[last][1] != "OR":
        bad.add(last)
    print(",".join(sorted(bad)))

main()
