# Day 15: HASH algorithm; part 2 simulates 256 boxes of lenses (insertion-ordered dicts) and sums focusing power.
import sys

def h(s):
    v = 0
    for ch in s: v = (v + ord(ch)) * 17 % 256
    return v

steps = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split(",")
print(sum(h(s) for s in steps))
boxes = [{} for _ in range(256)]
for s in steps:
    if s.endswith("-"):
        boxes[h(s[:-1])].pop(s[:-1], None)
    else:
        label, f = s.split("=")
        boxes[h(label)][label] = int(f)
print(sum((b + 1) * (i + 1) * f for b, box in enumerate(boxes) for i, f in enumerate(box.values())))
