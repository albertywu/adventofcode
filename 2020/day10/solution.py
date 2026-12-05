# Day 10: sorted adapters; part 1 = (#1-diffs)*(#3-diffs); part 2 = DP count of valid chains (steps of 1..3).
import sys
a = sorted(int(x) for x in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split())
a = [0] + a + [a[-1] + 3]
d = [y - x for x, y in zip(a, a[1:])]
print(d.count(1) * d.count(3))
ways = {0: 1}
for x in a[1:]:
    ways[x] = sum(ways.get(x - k, 0) for k in (1, 2, 3))
print(ways[a[-1]])
