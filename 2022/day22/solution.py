# Day 22: part 1 wraps within the flat map. Part 2 folds the net into a cube: BFS over the 50x50 faces rolling a 3D
# frame (normal, right, down) from face to face; leaving a face, the neighbour is the face whose normal equals the
# direction of travel, and the position along the shared edge is matched via the edge's 3D direction.
import sys, re

raw = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split("\n")
sep = raw.index("")
grid = raw[:sep]
path = re.findall(r"\d+|[LR]", raw[sep + 1])
H = len(grid); W = max(len(r) for r in grid)
grid = [r.ljust(W) for r in grid]
N = int((sum(c != " " for r in grid for c in r) // 6) ** 0.5)

neg = lambda v: tuple(-x for x in v)
frames = {}
start = next(((0, c // N) for c in range(W) if grid[0][c] != " "))
frames[start] = ((0, 0, 1), (1, 0, 0), (0, 1, 0))
queue = [start]
for fr, fc in queue:
    n, r, d = frames[(fr, fc)]
    for (dr, dc), new in (((0, 1), (r, neg(n), d)), ((0, -1), (neg(r), n, d)),
                          ((1, 0), (d, r, neg(n))), ((-1, 0), (neg(d), r, n))):
        nb = (fr + dr, fc + dc)
        if nb not in frames and 0 <= nb[0] * N < H and 0 <= nb[1] * N < W and grid[nb[0] * N][nb[1] * N] != " ":
            frames[nb] = new
            queue.append(nb)

DR = [(0, 1), (1, 0), (0, -1), (-1, 0)]
def vec(frame, facing):
    n, r, d = frame
    return [r, d, neg(r), neg(d)][facing]

def step_flat(r, c, f):
    dr, dc = DR[f]
    nr, nc = r + dr, c + dc
    if not (0 <= nr < H and 0 <= nc < W and grid[nr][nc] != " "):
        nr, nc = r, c
        while 0 <= nr - dr < H and 0 <= nc - dc < W and grid[nr - dr][nc - dc] != " ":
            nr -= dr; nc -= dc
    return nr, nc, f

def step_cube(r, c, f):
    dr, dc = DR[f]
    nr, nc = r + dr, c + dc
    if 0 <= nr < H and 0 <= nc < W and grid[nr][nc] != " ":
        return nr, nc, f
    face = (r // N, c // N)
    fn, fr_, fd_ = frames[face]
    travel = vec(frames[face], f)
    target = next(k for k, fm in frames.items() if fm[0] == travel)
    gn, gr, gd = frames[target]
    nf = next(k for k in range(4) if vec(frames[target], k) == neg(fn))
    edge = next(v for v in (fr_, neg(fr_), fd_, neg(fd_)) if v not in (travel, neg(travel)))
    lr, lc = r % N, c % N
    t = lc if edge == fr_ else N - 1 - lc if edge == neg(fr_) else lr if edge == fd_ else N - 1 - lr
    # position along the edge on the target face, then the entering side from the new facing
    along_r = t if edge == gd else N - 1 - t
    along_c = t if edge == gr else N - 1 - t
    if nf == 0: rr, cc = along_r, 0
    elif nf == 2: rr, cc = along_r, N - 1
    elif nf == 1: rr, cc = 0, along_c
    else: rr, cc = N - 1, along_c
    return target[0] * N + rr, target[1] * N + cc, nf

def walk(step):
    r, c, f = 0, grid[0].index("."), 0
    for tok in path:
        if tok == "L": f = (f - 1) % 4
        elif tok == "R": f = (f + 1) % 4
        else:
            for _ in range(int(tok)):
                nr, nc, nf = step(r, c, f)
                if grid[nr][nc] == "#": break
                r, c, f = nr, nc, nf
    return 1000 * (r + 1) + 4 * (c + 1) + f

print(walk(step_flat))
print(walk(step_cube))
