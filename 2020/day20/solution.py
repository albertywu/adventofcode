# Backtracking jigsaw over the 8 orientations of every tile; part 1 = corner id product, part 2 = sea monster scan.
import sys
from math import isqrt
blocks = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n\n")
ids, grids = [], []
for b in blocks:
    l = b.split("\n")
    ids.append(int(l[0][5:-1]))
    grids.append(l[1:])

def rot(g): return ["".join(g[len(g) - 1 - r][c] for r in range(len(g))) for c in range(len(g[0]))]
def flip(g): return [row[::-1] for row in g]
def orients(g):
    out = []
    for _ in range(4):
        out += [g, flip(g)]
        g = rot(g)
    return out

ors = [orients(g) for g in grids]
n = len(ids)
side = isqrt(n)
placed = [None] * n
used = [False] * n

def solve(pos):
    if pos == n:
        return True
    r, c = divmod(pos, side)
    for t in range(n):
        if used[t]:
            continue
        for o, g in enumerate(ors[t]):
            if c and "".join(row[-1] for row in ors[placed[pos - 1][0]][placed[pos - 1][1]]) != "".join(row[0] for row in g):
                continue
            if r and ors[placed[pos - side][0]][placed[pos - side][1]][-1] != g[0]:
                continue
            used[t] = True
            placed[pos] = (t, o)
            if solve(pos + 1):
                return True
            used[t] = False
    return False

assert solve(0)
p = 1
for pos in (0, side - 1, n - side, n - 1):
    p *= ids[placed[pos][0]]
print(p)

image = []
for r in range(side):
    for k in range(1, 9):
        image.append("".join(ors[placed[r * side + c][0]][placed[r * side + c][1]][k][1:9] for c in range(side)))
monster = ["                  # ", "#    ##    ##    ###", " #  #  #  #  #  #   "]
cells = [(r, c) for r, row in enumerate(monster) for c, ch in enumerate(row) if ch == "#"]
total = sum(row.count("#") for row in image)
for g in orients(image):
    hit = set()
    for r in range(len(g) - 2):
        for c in range(len(g[0]) - 19):
            if all(g[r + dr][c + dc] == "#" for dr, dc in cells):
                hit |= {(r + dr, c + dc) for dr, dc in cells}
    if hit:
        print(total - len(hit))
        break
