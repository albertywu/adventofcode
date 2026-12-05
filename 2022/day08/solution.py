# For each tree look in 4 directions: visible if all trees on one side are shorter (p1); scenic score = product of view distances (p2).
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
g = [list(map(int, l)) for l in open(path).read().split("\n") if l]
R, C = len(g), len(g[0])
p1 = p2 = 0
for r in range(R):
    for c in range(C):
        h = g[r][c]
        visible = False
        score = 1
        for dr, dc in ((0, 1), (0, -1), (1, 0), (-1, 0)):
            rr, cc, dist, blocked = r + dr, c + dc, 0, False
            while 0 <= rr < R and 0 <= cc < C:
                dist += 1
                if g[rr][cc] >= h:
                    blocked = True
                    break
                rr += dr
                cc += dc
            visible |= not blocked
            score *= dist
        p1 += visible
        p2 = max(p2, score)
print(p1)
print(p2)
