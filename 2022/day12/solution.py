# One BFS from E walking downhill in reverse (can step to neighbor if its height >= current-1): p1 = distance to S, p2 = nearest 'a'.
import sys
from collections import deque
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
g = [l for l in open(path).read().split("\n") if l]
R, C = len(g), len(g[0])
for r in range(R):
    for c in range(C):
        if g[r][c] == "S": S = (r, c)
        if g[r][c] == "E": E = (r, c)

def height(ch):
    return {"S": "a", "E": "z"}.get(ch, ch)

dist = {E: 0}
q = deque([E])
p1 = p2 = None
while q:
    r, c = q.popleft()
    h = ord(height(g[r][c]))
    if (r, c) == S: p1 = dist[(r, c)]
    if p2 is None and height(g[r][c]) == "a": p2 = dist[(r, c)]
    for nr, nc in ((r + 1, c), (r - 1, c), (r, c + 1), (r, c - 1)):
        if 0 <= nr < R and 0 <= nc < C and (nr, nc) not in dist and ord(height(g[nr][nc])) >= h - 1:
            dist[(nr, nc)] = dist[(r, c)] + 1
            q.append((nr, nc))
print(p1)
print(p2)
