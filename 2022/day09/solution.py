# Simulate a rope of N knots; each knot follows the one before it by sign-clamped steps. Count distinct tail cells (N=2, N=10).
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
moves = [l.split() for l in open(path).read().split("\n") if l]
D = {"R": (1, 0), "L": (-1, 0), "U": (0, 1), "D": (0, -1)}

def sign(x):
    return (x > 0) - (x < 0)

def simulate(n):
    knots = [(0, 0)] * n
    seen = {(0, 0)}
    for d, k in moves:
        dx, dy = D[d]
        for _ in range(int(k)):
            knots[0] = (knots[0][0] + dx, knots[0][1] + dy)
            for i in range(1, n):
                hx, hy = knots[i - 1]
                tx, ty = knots[i]
                if abs(hx - tx) > 1 or abs(hy - ty) > 1:
                    knots[i] = (tx + sign(hx - tx), ty + sign(hy - ty))
            seen.add(knots[-1])
    return len(seen)

print(simulate(2))
print(simulate(10))
