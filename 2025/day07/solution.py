# Row-by-row beam simulation with timeline counts per column: splits counted for p1, total timelines for p2.
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
rows = open(path).read().split()
W = len(rows[0])
beams = {rows[0].index("S"): 1}
splits = 0
for row in rows[1:]:
    nxt = {}
    for x, c in beams.items():
        if row[x] == "^":
            splits += 1
            for nx in (x - 1, x + 1):
                if 0 <= nx < W:
                    nxt[nx] = nxt.get(nx, 0) + c
        else:
            nxt[x] = nxt.get(x, 0) + c
    beams = nxt
print(splits)
print(sum(beams.values()))
