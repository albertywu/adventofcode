# Pairs "a-b,c-d": p1 counts fully-contained ranges, p2 counts any overlap.
import re
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
p1 = p2 = 0
for line in open(path).read().split("\n"):
    if not line:
        continue
    a, b, c, d = map(int, re.findall(r"\d+", line))
    if (a <= c and d <= b) or (c <= a and b <= d):
        p1 += 1
    if a <= d and c <= b:
        p2 += 1
print(p1)
print(p2)
