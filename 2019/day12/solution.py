# N-body: simulate 1000 steps for energy; axes are independent, so part 2 = LCM of per-axis cycle lengths.
import os, re, sys
from math import gcd

def parse(path):
    rows = [list(map(int, re.findall(r"-?\d+", l))) for l in open(path) if l.strip()]
    return [[r[a] for r in rows] for a in range(3)]  # per axis: positions of each moon

def step(p, v):
    n = len(p)
    for i in range(n):
        for j in range(n):
            v[i] += (p[j] > p[i]) - (p[j] < p[i])
    for i in range(n):
        p[i] += v[i]

def energy(axes, steps):
    ps = [a[:] for a in axes]
    vs = [[0] * len(a) for a in axes]
    for _ in range(steps):
        for a in range(3):
            step(ps[a], vs[a])
    return sum(sum(abs(ps[a][i]) for a in range(3)) * sum(abs(vs[a][i]) for a in range(3))
               for i in range(len(ps[0])))

def period(a):
    p, v = a[:], [0] * len(a)
    n = 0
    while True:
        step(p, v)
        n += 1
        if p == a and not any(v):
            return n

def main():
    axes = parse(sys.argv[1] if len(sys.argv) > 1 else "input.txt")
    print(energy(axes, int(os.environ.get("STEPS", 1000))))
    l = 1
    for a in axes:
        t = period(a)
        l = l * t // gcd(l, t)
    print(l)

main()
