# Flood-fill regions; perimeter = plot edges facing a different plant, sides = number of region corners.
import sys

path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
g = open(path).read().split()
R, C = len(g), len(g[0])

def at(r, c):
    return g[r][c] if 0 <= r < R and 0 <= c < C else None

seen = set()
p1 = p2 = 0
for sr in range(R):
    for sc in range(C):
        if (sr, sc) in seen:
            continue
        ch = g[sr][sc]
        seen.add((sr, sc))
        stack = [(sr, sc)]
        cells = []
        while stack:
            r, c = stack.pop()
            cells.append((r, c))
            for dr, dc in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                nr, nc = r + dr, c + dc
                if at(nr, nc) == ch and (nr, nc) not in seen:
                    seen.add((nr, nc))
                    stack.append((nr, nc))
        perim = corners = 0
        for r, c in cells:
            for dr, dc in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                if at(r + dr, c + dc) != ch:
                    perim += 1
            # corners: for each diagonal direction, check the two orthogonal neighbours and the diagonal
            for dr, dc in ((1, 1), (1, -1), (-1, 1), (-1, -1)):
                a = at(r + dr, c) == ch
                b = at(r, c + dc) == ch
                d = at(r + dr, c + dc) == ch
                if (not a and not b) or (a and b and not d):
                    corners += 1
        p1 += len(cells) * perim
        p2 += len(cells) * corners
print(p1)
print(p2)
