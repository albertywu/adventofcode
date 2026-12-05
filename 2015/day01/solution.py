# Day 1: track floor with +1/-1 per paren; part 2 = first index where floor hits -1.
import sys
s = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()
floor, first = 0, 0
for i, c in enumerate(s, 1):
    floor += 1 if c == "(" else -1
    if floor == -1 and not first:
        first = i
print(floor)
print(first)
