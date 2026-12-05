# Paint every claim onto a 1000x1000 grid counting coverage; part 2 is the claim whose cells are all covered once.
import re, sys
claims = [tuple(map(int, re.findall(r"\d+", l))) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt")]
N = 1000
grid = [[0] * N for _ in range(N)]
for _, x, y, w, h in claims:
    for i in range(y, y + h):
        for j in range(x, x + w):
            grid[i][j] += 1
print(sum(c > 1 for row in grid for c in row))
for cid, x, y, w, h in claims:
    if all(grid[i][j] == 1 for i in range(y, y + h) for j in range(x, x + w)):
        print(cid)
        break
