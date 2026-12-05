# Simulate pushes on the grid. Part 2 widens the map; vertical pushes recurse over both halves of a box.
import sys

path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
top, moves = open(path).read().strip().split("\n\n")
moves = moves.replace("\n", "")
D = {"^": (-1, 0), "v": (1, 0), "<": (0, -1), ">": (0, 1)}

def run(grid, boxch):
    g = [list(r) for r in grid]
    r, c = next((i, row.index("@")) for i, row in enumerate(g) if "@" in row)
    for m in moves:
        dr, dc = D[m]
        # collect cells to move (BFS over pushed cells)
        todo, seen, ok, i = [(r, c)], {(r, c)}, True, 0
        while i < len(todo):
            y, x = todo[i]; i += 1
            ny, nx = y + dr, x + dc
            ch = g[ny][nx]
            if ch == "#":
                ok = False
                break
            nxt = []
            if ch == "O":
                nxt = [(ny, nx)]
            elif ch == "[":
                nxt = [(ny, nx), (ny, nx + 1)] if dc == 0 else [(ny, nx)]
            elif ch == "]":
                nxt = [(ny, nx), (ny, nx - 1)] if dc == 0 else [(ny, nx)]
            for p in nxt:
                if p not in seen:
                    seen.add(p); todo.append(p)
        if not ok:
            continue
        vals = {p: g[p[0]][p[1]] for p in todo}
        for p in todo:
            g[p[0]][p[1]] = "."
        for (y, x), v in vals.items():
            g[y + dr][x + dc] = v
        r, c = r + dr, c + dc
    return sum(100 * y + x for y, row in enumerate(g) for x, ch in enumerate(row) if ch == boxch)

rows = top.split("\n")
wide = ["".join({"#": "##", "O": "[]", ".": "..", "@": "@."}[ch] for ch in row) for row in rows]
print(run(rows, "O"))
print(run(wide, "["))
