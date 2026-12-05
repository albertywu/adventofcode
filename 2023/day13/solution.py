# Day 13: mirror lines. For each candidate line count mismatching cells across it; part 1 wants 0, part 2 wants exactly 1.
import sys

def summarize(grid, want):
    h, w = len(grid), len(grid[0])
    for r in range(1, h):
        bad = sum(grid[r-1-k][c] != grid[r+k][c] for k in range(min(r, h-r)) for c in range(w))
        if bad == want: return 100 * r
    for c in range(1, w):
        bad = sum(grid[y][c-1-k] != grid[y][c+k] for k in range(min(c, w-c)) for y in range(h))
        if bad == want: return c
    return 0

blocks = [b.split("\n") for b in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n\n")]
print(sum(summarize(b, 0) for b in blocks))
print(sum(summarize(b, 1) for b in blocks))
