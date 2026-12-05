# Day 9: part 1 compacts block by block with two pointers; part 2 moves whole files (highest id first) into the leftmost fitting gap.
import sys
s = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()
blocks, files, gaps = [], [], []
for i, ch in enumerate(s):
    n = int(ch)
    if i % 2 == 0:
        files.append([len(blocks), n]); blocks += [i // 2] * n
    else:
        gaps.append([len(blocks), n]); blocks += [-1] * n
b = blocks[:]
i, j = 0, len(b) - 1
while True:
    while i < j and b[i] != -1: i += 1
    while i < j and b[j] == -1: j -= 1
    if i >= j: break
    b[i], b[j] = b[j], -1
print(sum(k * v for k, v in enumerate(b) if v >= 0))
total = 0
for fid in range(len(files) - 1, -1, -1):
    pos, n = files[fid]
    for g in gaps:
        if g[0] >= pos: break
        if g[1] >= n:
            pos = g[0]; g[0] += n; g[1] -= n
            break
    total += fid * (pos * n + n * (n - 1) // 2)
print(total)
