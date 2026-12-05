# Day 15: part 1 merges per-sensor intervals on one row; part 2 intersects the diagonals just outside each sensor's
# diamond (the lone gap must lie on such a crossing) and tests candidates against every sensor.
import sys, re

S = []
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    if line.strip():
        sx, sy, bx, by = map(int, re.findall(r"-?\d+", line))
        S.append((sx, sy, bx, by, abs(sx - bx) + abs(sy - by)))
small = max(abs(v) for s in S for v in s[:4]) <= 100  # the example uses row 10 / limit 20
ROW, LIM = (10, 20) if small else (2000000, 4000000)

iv = sorted((sx - (r - abs(sy - ROW)), sx + (r - abs(sy - ROW))) for sx, sy, _, _, r in S if r >= abs(sy - ROW))
covered, hi = 0, None
for a, b in iv:
    if hi is None or a > hi:
        covered += b - a + 1; hi = b
    elif b > hi:
        covered += b - hi; hi = b
beacons = {bx for _, _, bx, by, _ in S if by == ROW}
print(covered - len(beacons))

asc = {sy - sx + d for sx, sy, _, _, r in S for d in (r + 1, -r - 1)}   # y - x = c
desc = {sy + sx + d for sx, sy, _, _, r in S for d in (r + 1, -r - 1)}  # x + y = c
for a in asc:
    for b in desc:
        if (a + b) % 2: continue
        x, y = (b - a) // 2, (a + b) // 2
        if 0 <= x <= LIM and 0 <= y <= LIM and all(abs(x - sx) + abs(y - sy) > r for sx, sy, _, _, r in S):
            print(x * 4000000 + y)
            raise SystemExit
