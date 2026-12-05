# DP over prefixes: ways[i] = number of ways to tile design[:i]; part 1 counts ways > 0, part 2 sums ways.
import sys

path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
head, body = open(path).read().strip().split("\n\n")
towels = head.split(", ")
designs = body.split("\n")

def ways(design):
    w = [1] + [0] * len(design)
    for i in range(1, len(design) + 1):
        w[i] = sum(w[i - len(t)] for t in towels if len(t) <= i and design.endswith(t, 0, i))
    return w[-1]

counts = [ways(d) for d in designs]
print(sum(1 for c in counts if c))
print(sum(counts))
