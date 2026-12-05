# Dijkstra over burrow states (hallway + 4 room stacks). Moves: room top -> hallway stop, or hallway -> its own room
# (only when that room holds no strangers); entering a room is always taken greedily since it is never worse.
import heapq, sys

COST = (1, 10, 100, 1000)
DOORS = (2, 4, 6, 8)
STOPS = (0, 1, 3, 5, 7, 9, 10)

def solve(rooms, depth):
    start = ((-1,) * 11, tuple(tuple(r) for r in rooms))  # rooms listed bottom -> top
    pq = [(0, start)]
    best = {start: 0}
    while pq:
        cost, state = heapq.heappop(pq)
        if best[state] < cost: continue
        hall, rms = state
        if all(len(r) == depth and all(a == i for a in r) for i, r in enumerate(rms)):
            return cost
        nxt = []
        # hallway -> room
        for i, t in enumerate(hall):
            if t < 0 or any(a != t for a in rms[t]): continue
            door = DOORS[t]
            lo, hi = sorted((i, door))
            if any(hall[k] >= 0 for k in range(lo, hi + 1) if k != i): continue
            h = list(hall); h[i] = -1
            r = list(rms); r[t] = rms[t] + (t,)
            nxt = [(cost + (hi - lo + depth - len(rms[t])) * COST[t], (tuple(h), tuple(r)))]
            break
        else:
            for r_i, room in enumerate(rms):
                if not room or all(a == r_i for a in room): continue
                t = room[-1]; door = DOORS[r_i]
                for j in STOPS:
                    lo, hi = sorted((j, door))
                    if any(hall[k] >= 0 for k in range(lo, hi + 1)): continue
                    h = list(hall); h[j] = t
                    r = list(rms); r[r_i] = room[:-1]
                    nxt.append((cost + (hi - lo + depth - len(room) + 1) * COST[t], (tuple(h), tuple(r))))
        for c, s in nxt:
            if c < best.get(s, 1 << 60):
                best[s] = c; heapq.heappush(pq, (c, s))

lines = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split("\n")
rows = [[ord(l[x + 1]) - 65 for x in DOORS] for l in lines[2:4]]  # top row, bottom row
print(solve([[rows[1][i], rows[0][i]] for i in range(4)], 2))
extra = [[3, 3], [2, 1], [1, 0], [0, 2]]  # unfolded rows "DCBA" and "DBAC", per room top -> bottom
print(solve([[rows[1][i], extra[i][1], extra[i][0], rows[0][i]] for i in range(4)], 4))
