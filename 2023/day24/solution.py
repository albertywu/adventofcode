# Day 24: part 1 intersects 2D paths with exact integer cross products. Part 2: cross-product equations of 3 hailstones are linear in (p, v);
# solve the 6x6 system by Gaussian elimination modulo the prime 2**61-1 (the true solution is a small integer, so it is recovered exactly).
import sys

stones = []
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n"):
    p, v = line.split("@")
    stones.append((tuple(map(int, p.split(","))), tuple(map(int, v.split(",")))))

LO, HI = 200000000000000, 400000000000000
count = 0
for i in range(len(stones)):
    (px, py, _), (vx, vy, _) = stones[i]
    for j in range(i + 1, len(stones)):
        (qx, qy, _), (wx, wy, _) = stones[j]
        den = vx * wy - vy * wx
        if den == 0: continue
        tn = (qx - px) * wy - (qy - py) * wx  # t = tn/den (hailstone i)
        sn = (qx - px) * vy - (qy - py) * vx  # s = sn/den (hailstone j)
        if den < 0: den, tn, sn = -den, -tn, -sn
        if tn < 0 or sn < 0: continue
        if LO * den <= px * den + tn * vx <= HI * den and LO * den <= py * den + tn * vy <= HI * den:
            count += 1
print(count)

M = (1 << 61) - 1
def cross(a, b): return (a[1]*b[2] - a[2]*b[1], a[2]*b[0] - a[0]*b[2], a[0]*b[1] - a[1]*b[0])
def sub(a, b): return tuple(x - y for x, y in zip(a, b))

(p1, v1) = stones[0]
rows = []
for pa, va in stones[1:3]:
    dv, dp = sub(v1, va), sub(p1, pa)
    c1, c2 = cross(p1, v1), cross(pa, va)
    rhs = sub(c1, c2)
    rows.append(([0, dv[2], -dv[1], 0, -dp[2], dp[1]], rhs[0]))
    rows.append(([-dv[2], 0, dv[0], dp[2], 0, -dp[0]], rhs[1]))
    rows.append(([dv[1], -dv[0], 0, -dp[1], dp[0], 0], rhs[2]))
A = [[x % M for x in r] + [b % M] for r, b in rows]
for col in range(6):
    piv = next(r for r in range(col, 6) if A[r][col])
    A[col], A[piv] = A[piv], A[col]
    inv = pow(A[col][col], M - 2, M)
    A[col] = [x * inv % M for x in A[col]]
    for r in range(6):
        if r != col and A[r][col]:
            f = A[r][col]
            A[r] = [(x - f * y) % M for x, y in zip(A[r], A[col])]
sol = [A[i][6] if A[i][6] < M // 2 else A[i][6] - M for i in range(6)]
print(sum(sol[:3]))
