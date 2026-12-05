# Part 1: min wait over buses. Part 2: sieve - extend timestamp by the running lcm until each bus lines up.
import sys
lines = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split("\n")
t0 = int(lines[0])
buses = [(i, int(b)) for i, b in enumerate(lines[1].split(",")) if b != "x"]
w, b = min((-t0 % b, b) for _, b in buses)
print(w * b)
t, step = 0, 1
for off, b in buses:
    while (t + off) % b:
        t += step
    step *= b
print(t)
