# Split the worksheet into problems at all-space columns; p1 reads numbers by row within a block.
import sys
from math import prod
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
lines = open(path).read().split("\n")
while lines and not lines[-1].strip():
    lines.pop()
W = max(map(len, lines))
lines = [l.ljust(W) for l in lines]
blocks, cur = [], []
for x in range(W):
    col = [l[x] for l in lines]
    if all(c == " " for c in col):
        if cur:
            blocks.append(cur)
        cur = []
    else:
        cur.append(col)
if cur:
    blocks.append(cur)

def apply(op, nums):
    return sum(nums) if op == "+" else prod(nums)

p1 = 0
for b in blocks:
    op = b[0][-1]
    rows = ["".join(c[r] for c in b) for r in range(len(lines) - 1)]
    p1 += apply(op, [int(r) for r in rows])
print(p1)
p2 = 0
for b in blocks:
    op = b[0][-1]
    p2 += apply(op, [int("".join(c[:-1])) for c in b])
print(p2)
