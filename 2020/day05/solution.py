# Day 5: boarding pass is a 10-bit binary number (B/R = 1); part 2 is the one missing id between min and max.
import sys
ids = {int(l.strip().translate(str.maketrans("FBLR", "0101")), 2) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()}
print(max(ids))
print(next(i for i in range(min(ids), max(ids)) if i not in ids))
