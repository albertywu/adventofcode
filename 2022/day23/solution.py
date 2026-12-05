# Day 23: simulate elf proposal rounds on a set of coordinates; part 1 = empty tiles in the bounding box after
# 10 rounds, part 2 = first round in which nobody moves.
import sys
from collections import Counter

elves = {(r, c) for r, line in enumerate(open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split("\n"))
         for c, ch in enumerate(line) if ch == "#"}
# (cells to check, step) per direction: N, S, W, E
RULES = [(((-1, -1), (-1, 0), (-1, 1)), (-1, 0)), (((1, -1), (1, 0), (1, 1)), (1, 0)),
         (((-1, -1), (0, -1), (1, -1)), (0, -1)), (((-1, 1), (0, 1), (1, 1)), (0, 1))]
AROUND = [(dr, dc) for dr in (-1, 0, 1) for dc in (-1, 0, 1) if (dr, dc) != (0, 0)]

def rnd(elves, k):
    props = {}
    for r, c in elves:
        if not any((r + dr, c + dc) in elves for dr, dc in AROUND): continue
        for i in range(4):
            cells, (sr, sc) = RULES[(k + i) % 4]
            if not any((r + dr, c + dc) in elves for dr, dc in cells):
                props[(r, c)] = (r + sr, c + sc)
                break
    count = Counter(props.values())
    moves = {a: b for a, b in props.items() if count[b] == 1}
    return ({moves.get(e, e) for e in elves}), bool(moves)

k = 0
while True:
    elves, moved = rnd(elves, k)
    k += 1
    if k == 10:
        rs = [r for r, _ in elves]; cs = [c for _, c in elves]
        print((max(rs) - min(rs) + 1) * (max(cs) - min(cs) + 1) - len(elves))
    if not moved: break
print(k)
