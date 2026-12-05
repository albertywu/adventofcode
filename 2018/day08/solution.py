# Recursive parse of the tree: returns (metadata sum, node value) for each node.
import sys
nums = list(map(int, open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()))
sys.setrecursionlimit(10000)

def parse(i):
    nc, nm = nums[i], nums[i + 1]
    i += 2
    kids, total = [], 0
    for _ in range(nc):
        (s, v), i = parse(i)
        kids.append(v)
        total += s
    meta = nums[i:i + nm]
    total += sum(meta)
    if nc == 0:
        value = sum(meta)
    else:
        value = sum(kids[m - 1] for m in meta if 1 <= m <= nc)
    return (total, value), i + nm

(t, v), _ = parse(0)
print(t)
print(v)
