# Day 12: count arrangements per row with a memoized DP over (position, group index).
# Part 2 unfolds each row five times (joined by '?').
import sys
from functools import lru_cache


def count(s, groups):
    n, m = len(s), len(groups)

    @lru_cache(maxsize=None)
    def f(i, j):
        if i >= n:
            return 1 if j == m else 0
        res = 0
        if s[i] in ".?":
            res += f(i + 1, j)
        if s[i] in "#?" and j < m:
            g = groups[j]
            if i + g <= n and "." not in s[i:i + g] and (i + g == n or s[i + g] != "#"):
                res += f(i + g + 1, j + 1)
        return res

    return f(0, 0)


p1 = p2 = 0
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    if not line.strip():
        continue
    s, g = line.split()
    groups = tuple(int(x) for x in g.split(","))
    p1 += count(s, groups)
    p2 += count("?".join([s] * 5), groups * 5)
print(p1)
print(p2)
