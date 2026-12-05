# Brute-force press time t: disc i (1-based) needs (start + t + i) % size == 0. Part 2 adds an 11-slot disc at 0.
import re, sys

discs = [tuple(map(int, re.findall(r"\d+", l))) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt")]
discs = [(n, p) for _, n, _, p in discs]

def first_time(discs):
    t = 0
    while not all((p + t + i) % n == 0 for i, (n, p) in enumerate(discs, 1)):
        t += 1
    return t

print(first_time(discs))
print(first_time(discs + [(11, 0)]))
