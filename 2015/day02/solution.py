# Day 2: per box (l,w,h): paper = surface + smallest face; ribbon = smallest face perimeter + volume.
import sys
paper = ribbon = 0
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    if not line.strip():
        continue
    a, b, c = sorted(int(x) for x in line.strip().split("x"))
    paper += 2 * (a * b + b * c + a * c) + a * b
    ribbon += 2 * (a + b) + a * b * c
print(paper)
print(ribbon)
