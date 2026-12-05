# Part 1: count bots within strongest bot's radius. Part 2: best-first octree subdivision keyed by
# (-bots in range, min distance to origin, size); the first unit cell popped is optimal.
import sys, re, heapq

def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
    bots = [tuple(map(int, re.findall(r"-?\d+", l))) for l in open(path) if l.strip()]
    sx, sy, sz, sr = max(bots, key=lambda b: b[3])
    p1 = sum(abs(x - sx) + abs(y - sy) + abs(z - sz) <= sr for x, y, z, r in bots)

    def gap(lo, hi, v):  # distance from v to interval [lo, hi]
        return lo - v if v < lo else v - hi if v > hi else 0

    def count(x, y, z, s):
        return sum(gap(x, x + s - 1, bx) + gap(y, y + s - 1, by) + gap(z, z + s - 1, bz) <= r
                   for bx, by, bz, r in bots)

    def mind(x, y, z, s):
        return sum(gap(c, c + s - 1, 0) for c in (x, y, z))

    ext = max(max(abs(b[0]), abs(b[1]), abs(b[2])) + b[3] for b in bots)
    size = 1
    while size <= 2 * ext:
        size *= 2
    x0 = y0 = z0 = -size // 2
    heap = [(-count(x0, y0, z0, size), mind(x0, y0, z0, size), size, x0, y0, z0)]
    p2 = None
    while heap:
        nc, d, s, x, y, z = heapq.heappop(heap)
        if s == 1:
            p2 = d
            break
        h = s // 2
        for dx in (0, h):
            for dy in (0, h):
                for dz in (0, h):
                    cx, cy, cz = x + dx, y + dy, z + dz
                    heapq.heappush(heap, (-count(cx, cy, cz, h), mind(cx, cy, cz, h), h, cx, cy, cz))
    print(p1)
    print(p2)

main()
