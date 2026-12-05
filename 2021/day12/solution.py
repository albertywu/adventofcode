# DFS over the cave graph counting paths start->end; big caves repeat, small caves once.
# Part 2 allows a single small cave (not start/end) to be visited twice.
import sys
from collections import defaultdict
adj = defaultdict(list)
for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split():
    a, b = l.split("-")
    adj[a].append(b)
    adj[b].append(a)

def count(node, seen, twice):
    if node == "end":
        return 1
    total = 0
    for nxt in adj[node]:
        if nxt == "start":
            continue
        if nxt.islower() and nxt in seen:
            if twice:
                total += count(nxt, seen, False)
        else:
            total += count(nxt, seen | {nxt} if nxt.islower() else seen, twice)
    return total

print(count("start", frozenset({"start"}), False))
print(count("start", frozenset({"start"}), True))
