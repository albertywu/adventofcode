# Simulate the dial mod 100; part 1 counts rests at 0, part 2 counts every click that hits 0.
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
pos, p1, p2 = 50, 0, 0
for line in open(path).read().split():
    n = int(line[1:])
    # distance until the first click that hits 0 in this direction
    first = (100 - pos) % 100 if line[0] == "R" else pos
    if first == 0:
        first = 100
    if n >= first:
        p2 += 1 + (n - first) // 100
    pos = (pos + n * (1 if line[0] == "R" else -1)) % 100
    p1 += pos == 0
print(p1)
print(p2)
