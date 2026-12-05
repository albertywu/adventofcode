# Day 6: count hold times h in [0,T] with h*(T-h) > D. Part 2 treats the rows as single concatenated numbers.
import sys
tl, dl = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().splitlines()[:2]
def ways(t, d): return sum(1 for h in range(t + 1) if h * (t - h) > d)
ts, ds = tl.split(":")[1].split(), dl.split(":")[1].split()
p1 = 1
for t, d in zip(ts, ds): p1 *= ways(int(t), int(d))
print(p1)
print(ways(int("".join(ts)), int("".join(ds))))
