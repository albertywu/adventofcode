"""The workshop is self-similar: a block of level k is a template grid of level k-1
blocks, and a level-0 block is a mundane room with one doorway in the middle of each side.
In this input, along every side of every template only the middle sub-block's outward
doorway connects to anything inside its block, so every block behaves like a room with
four central doorways. Summarise a block by the 4x4 shortest distances between its
doorways (Dijkstra over the template grid of sub-block summaries, 1 step between
neighbouring blocks) and build up level by level. The workshop is room T after 8
expansions plus the mundane step: level 9. Day 12 part 2 is the free final star."""
import heapq
import re
import sys
from collections import deque

SIDES = "ULDR"
STEP = {"U": (-1, 0, "D"), "D": (1, 0, "U"), "L": (0, -1, "R"), "R": (0, 1, "L")}
LEVELS = 9
INF = float("inf")


def parse(path):
    text = open(path).read()
    rooms = {}
    for m in re.finditer(r'Room "(.)":\n\n(.*?)(?=\nRoom "|\Z)', text, re.S):
        template, mundane = (b.split("\n") for b in m.group(2).strip().split("\n\n"))
        rooms[m.group(1)] = (template, mundane)
    return rooms


def side_cells(n, side, i):
    return {"U": (0, i), "D": (n - 1, i), "L": (i, 0), "R": (i, n - 1)}[side]


def mundane_summary(g):
    """4x4 doorway distances inside one mundane room (BFS from each doorway)."""
    n = len(g)
    door = {}
    for s in SIDES:
        open_cells = [side_cells(n, s, i) for i in range(n) if g[side_cells(n, s, i)[0]][side_cells(n, s, i)[1]] == "."]
        if len(open_cells) != 1:
            raise ValueError("expected one doorway per side")
        door[s] = open_cells[0]
    out = []
    for a in SIDES:
        dist = {door[a]: 0}
        q = deque([door[a]])
        while q:
            r, c = q.popleft()
            for dr, dc, _ in STEP.values():
                nr, nc = r + dr, c + dc
                if 0 <= nr < n and 0 <= nc < n and g[nr][nc] == "." and (nr, nc) not in dist:
                    dist[(nr, nc)] = dist[(r, c)] + 1
                    q.append((nr, nc))
        out.append([dist.get(door[b], INF) for b in SIDES])
    return out


def live(summary, side):
    a = SIDES.index(side)
    return any(summary[a][b] < INF for b in range(4) if b != a)


def next_level(rooms, prev):
    out = {}
    for name, (tpl, _) in rooms.items():
        n = len(tpl)
        mid = n // 2
        for side in SIDES:  # only the middle doorway of each side may lead inside
            for i in range(n):
                r, c = side_cells(n, side, i)
                if i != mid and live(prev[tpl[r][c]], side):
                    raise ValueError("a non-middle doorway is open; this method does not apply")
        port = {s: side_cells(n, s, mid) + (s,) for s in SIDES}
        rows = []
        for a in SIDES:
            dist = {port[a]: 0}
            pq = [(0, port[a])]
            while pq:
                d, (r, c, s) = heapq.heappop(pq)
                if d > dist[(r, c, s)]:
                    continue
                m = prev[tpl[r][c]][SIDES.index(s)]
                moves = [((r, c, SIDES[b]), m[b]) for b in range(4) if SIDES[b] != s and m[b] < INF]
                dr, dc, back = STEP[s]
                if 0 <= r + dr < n and 0 <= c + dc < n:
                    moves.append(((r + dr, c + dc, back), 1))
                for v, w in moves:
                    if d + w < dist.get(v, INF):
                        dist[v] = d + w
                        heapq.heappush(pq, (d + w, v))
            rows.append([dist.get(port[b], INF) for b in SIDES])
        out[name] = rows
    return out


def main():
    rooms = parse(sys.argv[1] if len(sys.argv) > 1 else "input.txt")
    summary = {name: mundane_summary(m) for name, (_, m) in rooms.items()}
    for _ in range(LEVELS):
        summary = next_level(rooms, summary)
    print(summary["T"][SIDES.index("L")][SIDES.index("R")])
    print("*")


main()
