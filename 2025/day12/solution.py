# Per region: reject if present cells exceed the area, accept if every present fits in its own
# 3x3 block, otherwise exact backtracking (fill the first free cell with a piece, or leave it empty).
import sys, re
sys.setrecursionlimit(100000)
text = open(sys.argv[1] if len(sys.argv) > 1 else 'input.txt').read()
blocks = text.strip().split('\n\n')
shapes = []
for b in blocks:
    lines = b.split('\n')
    if lines[0].rstrip().endswith(':') and 'x' not in lines[0]:
        shapes.append([(r, c) for r, row in enumerate(lines[1:]) for c, ch in enumerate(row) if ch == '#'])

def orientations(cells):
    seen = set()
    cur = cells
    for _ in range(2):
        for _ in range(4):
            cur = [(c, -r) for r, c in cur]
            mr = min(r for r, c in cur); mc = min(c for r, c in cur)
            norm = tuple(sorted((r - mr, c - mc) for r, c in cur))
            seen.add(norm)
        cur = [(r, -c) for r, c in cur]
    out = []
    for o in seen:  # anchor = first cell in row-major order, offsets relative to it
        ar, ac = o[0]
        out.append([(r - ar, c - ac) for r, c in o])
    return out

orients = [orientations(s) for s in shapes]

def fits(w, h, counts):
    grid = [False] * (w * h)
    slack = w * h - sum(n * len(s) for n, s in zip(counts, shapes))
    counts = list(counts)
    def rec(pos, slack):
        while pos < w * h and grid[pos]: pos += 1
        if sum(counts) == 0: return True
        if pos >= w * h: return False
        r, c = divmod(pos, w)
        for k in range(len(counts)):
            if counts[k] == 0: continue
            for o in orients[k]:
                cells = []
                for dr, dc in o:
                    rr, cc = r + dr, c + dc
                    if not (0 <= rr < h and 0 <= cc < w) or grid[rr * w + cc]: break
                    cells.append(rr * w + cc)
                else:
                    for x in cells: grid[x] = True
                    counts[k] -= 1
                    ok = rec(pos + 1, slack)
                    counts[k] += 1
                    for x in cells: grid[x] = False
                    if ok: return True
        if slack > 0:
            grid[pos] = True
            ok = rec(pos + 1, slack - 1)
            grid[pos] = False
            return ok
        return False
    return rec(0, slack)

p1 = 0
for l in text.split('\n'):
    m = re.match(r'(\d+)x(\d+):\s*(.*)', l)
    if not m: continue
    w, h = int(m[1]), int(m[2]); counts = list(map(int, m[3].split()))
    area = sum(n * len(s) for n, s in zip(counts, shapes))
    if area > w * h: continue
    if (w // 3) * (h // 3) >= sum(counts) or fits(w, h, counts): p1 += 1
print(p1)
print('*')
