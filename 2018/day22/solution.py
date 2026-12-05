# Erosion levels computed on a dense grid. Part 1: sum of region types in the target rectangle.
# Part 2: A* over (x, y, tool); tool t is allowed in a region of type k iff t != k
# (0 = neither, 1 = torch, 2 = climbing gear; types 0 rocky, 1 wet, 2 narrow).
# The grid is capped at `cap`; any state outside costs >= cap to reach, so if the answer is
# <= cap the cap cannot have mattered, otherwise the cap is doubled and the search repeated.
import heapq
import sys


def build(depth, w, h, tx, ty):
    ero = [[0] * w for _ in range(h)]
    for y in range(h):
        for x in range(w):
            if (x == 0 and y == 0) or (x == tx and y == ty):
                gi = 0
            elif y == 0:
                gi = x * 16807
            elif x == 0:
                gi = y * 48271
            else:
                gi = ero[y][x - 1] * ero[y - 1][x]
            ero[y][x] = (gi + depth) % 20183
    return [[e % 3 for e in row] for row in ero]


def search(typ, w, h, tx, ty):
    def hfun(x, y, t):
        return abs(x - tx) + abs(y - ty) + (7 if t != 1 else 0)
    best = {(0, 0, 1): 0}
    pq = [(hfun(0, 0, 1), 0, 0, 0, 1)]
    while pq:
        _, g, x, y, t = heapq.heappop(pq)
        if (x, y, t) == (tx, ty, 1):
            return g
        if best.get((x, y, t), 1 << 60) < g:
            continue
        nxt = [(x, y, 3 - t - typ[y][x], g + 7)]  # the only other tool allowed here
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            nx, ny = x + dx, y + dy
            if 0 <= nx < w and 0 <= ny < h and t != typ[ny][nx]:
                nxt.append((nx, ny, t, g + 1))
        for nx, ny, nt, ng in nxt:
            if ng < best.get((nx, ny, nt), 1 << 60):
                best[(nx, ny, nt)] = ng
                heapq.heappush(pq, (ng + hfun(nx, ny, nt), ng, nx, ny, nt))
    return None


def main():
    text = open(sys.argv[1] if len(sys.argv) > 1 else 'input.txt').read().split()
    depth = int(text[1])
    tx, ty = map(int, text[3].split(','))
    cap = 2 * max(tx, ty) + 10
    while True:
        typ = build(depth, cap + 1, cap + 1, tx, ty)
        ans = search(typ, cap + 1, cap + 1, tx, ty)
        if ans is not None and ans <= cap:
            break
        cap *= 2
    print(sum(typ[y][x] for y in range(ty + 1) for x in range(tx + 1)))
    print(ans)


main()
