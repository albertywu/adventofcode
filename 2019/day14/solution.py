# Day 14: ORE needed for n FUEL via demand propagation with leftovers; part 2 binary-searches n for 1e12 ORE.
import sys
from collections import defaultdict

def parse(text):
    rx = {}
    for line in text.strip().splitlines():
        lhs, rhs = line.split(" => ")
        q, name = rhs.split()
        rx[name] = (int(q), [(int(a), b) for a, b in (t.split() for t in lhs.split(", "))])
    return rx

def ore_for(rx, fuel):
    need = defaultdict(int); need["FUEL"] = fuel; ore = 0
    todo = ["FUEL"]
    while todo:
        c = todo.pop()
        if need[c] <= 0: continue
        if c == "ORE": ore += need[c]; need[c] = 0; continue
        q, ins = rx[c]
        runs = -(-need[c] // q)
        need[c] -= runs * q   # leftover stays as negative demand
        for a, b in ins:
            need[b] += a * runs; todo.append(b)
    return ore

rx = parse(open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read())
print(ore_for(rx, 1))
lo, hi = 1, 1
while ore_for(rx, hi) <= 10**12: hi *= 2
while lo < hi:
    mid = (lo + hi + 1) // 2
    if ore_for(rx, mid) <= 10**12: lo = mid
    else: hi = mid - 1
print(lo)
