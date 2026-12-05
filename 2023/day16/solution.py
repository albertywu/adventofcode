# Day 16: trace light through mirrors/splitters with an explicit stack over (row, col, dir) states; part 2 tries every edge entry.
import sys

grid = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
H, W = len(grid), len(grid[0])
DR, DC = [-1, 0, 1, 0], [0, 1, 0, -1]  # up right down left

def energized(r, c, d):
    seen = set()
    stack = [(r, c, d)]
    while stack:
        r, c, d = stack.pop()
        if not (0 <= r < H and 0 <= c < W) or (r, c, d) in seen: continue
        seen.add((r, c, d))
        ch = grid[r][c]
        if ch == '/': dirs = [{0: 1, 1: 0, 2: 3, 3: 2}[d]]
        elif ch == '\\': dirs = [{0: 3, 3: 0, 1: 2, 2: 1}[d]]
        elif ch == '|' and d % 2 == 1: dirs = [0, 2]
        elif ch == '-' and d % 2 == 0: dirs = [1, 3]
        else: dirs = [d]
        for nd in dirs: stack.append((r + DR[nd], c + DC[nd], nd))
    return len({(r, c) for r, c, _ in seen})

print(energized(0, 0, 1))
best = 0
for i in range(H):
    best = max(best, energized(i, 0, 1), energized(i, W - 1, 3))
for j in range(W):
    best = max(best, energized(0, j, 2), energized(H - 1, j, 0))
print(best)
