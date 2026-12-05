# Day 10: iterate look-and-say 40 and 50 times, run-length encoding with itertools.groupby.
import sys
from itertools import groupby

s = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()
lengths = {}
for i in range(1, 51):
    s = "".join(str(len(list(g))) + k for k, g in groupby(s))
    lengths[i] = len(s)
print(lengths[40])
print(lengths[50])
