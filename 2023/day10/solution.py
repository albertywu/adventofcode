# Day 10: trace the loop from S; part 1 = loop length / 2; part 2 = shoelace area then Pick's theorem for interior tiles.
import sys
g = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
D = {"N": (-1, 0), "S": (1, 0), "E": (0, 1), "W": (0, -1)}
OPP = {"N": "S", "S": "N", "E": "W", "W": "E"}
P = {"|": "NS", "-": "EW", "L": "NE", "J": "NW", "7": "SW", "F": "SE"}
sr, sc = next((r, row.index("S")) for r, row in enumerate(g) if "S" in row)
# pick a direction out of S whose neighbour connects back
for d in "NESW":
    r, c = sr + D[d][0], sc + D[d][1]
    if 0 <= r < len(g) and 0 <= c < len(g[0]) and OPP[d] in P.get(g[r][c], ""): break
pts = [(sr, sc)]
while (r, c) != (sr, sc):
    pts.append((r, c))
    d = next(x for x in P[g[r][c]] if x != OPP[d])
    r, c = r + D[d][0], c + D[d][1]
n = len(pts)
area2 = abs(sum(pts[i][0] * pts[(i + 1) % n][1] - pts[(i + 1) % n][0] * pts[i][1] for i in range(n)))
print(n // 2)
print(area2 // 2 - n // 2 + 1)
