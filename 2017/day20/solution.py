# Simulate enough ticks for the swarm to settle; part 1 = closest particle at the end, part 2 = survivors after collisions.
import sys, re

path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
ps = [list(map(int, re.findall(r"-?\d+", l))) for l in open(path) if l.strip()]
TICKS = 1000

def step(p):
    p[3] += p[6]; p[4] += p[7]; p[5] += p[8]
    p[0] += p[3]; p[1] += p[4]; p[2] += p[5]

a = [p[:] for p in ps]
for _ in range(TICKS):
    for p in a:
        step(p)
print(min(range(len(a)), key=lambda i: abs(a[i][0]) + abs(a[i][1]) + abs(a[i][2])))

b = [p[:] for p in ps]
for _ in range(TICKS):
    seen = {}
    for p in b:
        seen[(p[0], p[1], p[2])] = seen.get((p[0], p[1], p[2]), 0) + 1
    b = [p for p in b if seen[(p[0], p[1], p[2])] == 1]
    for p in b:
        step(p)
print(len(b))
