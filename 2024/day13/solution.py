# Each machine is a 2x2 linear system solved with Cramer's rule; keep only non-negative integer solutions.
import re, sys

def cost(ax, ay, bx, by, px, py, limit):
    det = ax * by - ay * bx
    if det == 0:
        return 0
    na, ra = divmod(px * by - py * bx, det)
    nb, rb = divmod(ax * py - ay * px, det)
    if ra or rb or na < 0 or nb < 0:
        return 0
    if limit and (na > limit or nb > limit):
        return 0
    return 3 * na + nb

path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
machines = [tuple(map(int, re.findall(r"\d+", blk))) for blk in open(path).read().strip().split("\n\n")]
OFF = 10**13
print(sum(cost(*m, 100) for m in machines))
print(sum(cost(*m[:4], m[4] + OFF, m[5] + OFF, 0) for m in machines))
