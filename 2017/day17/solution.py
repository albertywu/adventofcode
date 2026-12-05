# Part 1: simulate 2017 insertions in a list. Part 2: 0 stays at index 0, so only track insertions landing at index 1.
import sys
step = int(open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read())
buf, pos = [0], 0
for v in range(1, 2018):
    pos = (pos + step) % len(buf) + 1
    buf.insert(pos, v)
print(buf[(buf.index(2017) + 1) % len(buf)])
pos, after0 = 0, 0
for v in range(1, 50_000_001):
    pos = (pos + step) % v + 1
    if pos == 1:
        after0 = v
print(after0)
