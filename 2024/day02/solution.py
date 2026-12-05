# Day 2: a report is safe if strictly monotone with steps of 1-3; part 2 tries removing each level.
import sys
p = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
rows = [list(map(int, l.split())) for l in open(p) if l.strip()]
def safe(r):
    d = [b - a for a, b in zip(r, r[1:])]
    return all(1 <= x <= 3 for x in d) or all(-3 <= x <= -1 for x in d)
print(sum(safe(r) for r in rows))
print(sum(any(safe(r[:i] + r[i + 1:]) for i in range(len(r))) for r in rows))
