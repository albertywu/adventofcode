# Day 13: compare nested packets recursively; part 2 sorts all packets with cmp_to_key and finds divider positions.
import sys, json
from functools import cmp_to_key

def cmp(a, b):
    if isinstance(a, int) and isinstance(b, int):
        return (a > b) - (a < b)
    if isinstance(a, int): a = [a]
    if isinstance(b, int): b = [b]
    for x, y in zip(a, b):
        c = cmp(x, y)
        if c: return c
    return (len(a) > len(b)) - (len(a) < len(b))

pk = [json.loads(l) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split("\n") if l.strip()]
p1 = sum(i + 1 for i in range(len(pk) // 2) if cmp(pk[2 * i], pk[2 * i + 1]) < 0)
d1, d2 = [[2]], [[6]]
pk += [d1, d2]
pk.sort(key=cmp_to_key(cmp))
print(p1)
print((pk.index(d1) + 1) * (pk.index(d2) + 1))
