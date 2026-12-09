"""Every non-# tile is a trace with exactly two connections. Model each pair of
neighbouring trace tiles as an edge that is on, off or unknown, and propagate:
  - a tile with two on edges turns its other edges off;
  - a tile whose on + unknown edges number exactly two turns them all on.
A tile's shape is known once all its edges are known.
Part 1 uses only those rules. Part 2 also needs one closed loop through every tile:
an edge joining the two ends of the same path is off unless it closes the full
loop. If propagation stalls, branch on an edge (undoing through a trail)."""
import sys

UP, RIGHT, DOWN, LEFT = 1, 2, 4, 8
SHAPES = {"|": UP | DOWN, "-": LEFT | RIGHT, "F": DOWN | RIGHT, "7": DOWN | LEFT,
          "L": UP | RIGHT, "J": UP | LEFT}
BY_MASK = {m: s for s, m in SHAPES.items()}
COST = {"|": 2, "-": 3, "F": 5, "7": 7, "L": 11, "J": 13}
OPPOSITE = {RIGHT: LEFT, DOWN: UP}


class Contradiction(Exception):
    pass


class Board:
    def __init__(self, grid, loop):
        self.loop = loop
        cid = {}
        for r, row in enumerate(grid):
            for c, ch in enumerate(row):
                if ch != "#":
                    cid[(r, c)] = len(cid)
        self.n = len(cid)
        self.pos = [None] * self.n
        for p, i in cid.items():
            self.pos[i] = p
        self.eu, self.ev, self.edir = [], [], []  # endpoints; direction from eu to ev
        self.inc = [[] for _ in range(self.n)]
        for (r, c), i in cid.items():
            for d, dr, dc in ((RIGHT, 0, 1), (DOWN, 1, 0)):
                j = cid.get((r + dr, c + dc))
                if j is not None:
                    e = len(self.eu)
                    self.eu.append(i)
                    self.ev.append(j)
                    self.edir.append(d)
                    self.inc[i].append(e)
                    self.inc[j].append(e)
        self.state = [-1] * len(self.eu)
        self.end = list(range(self.n))  # for a path endpoint: the other endpoint
        self.on = 0
        self.trail, self.queue = [], []
        for i, (r, c) in enumerate(self.pos):
            ch = grid[r][c]
            if ch in SHAPES:
                have = 0
                for e in self.inc[i]:
                    d = self.direction(e, i)
                    have |= d
                    self.set(e, 1 if SHAPES[ch] & d else 0)
                if SHAPES[ch] & ~have:
                    raise Contradiction("fixed tile points at an obstruction")
            self.queue.append(i)
        self.propagate()

    def direction(self, e, x):
        return self.edir[e] if x == self.eu[e] else OPPOSITE[self.edir[e]]

    def set(self, e, val):
        if self.state[e] == val:
            return
        if self.state[e] != -1:
            raise Contradiction
        self.state[e] = val
        self.trail.append(("edge", e))
        u, v = self.eu[e], self.ev[e]
        if val == 1:
            self.on += 1
            self.trail.append(("on",))
            if self.loop:
                a, b = self.end[u], self.end[v]
                if a == v:  # this edge closes a loop: it must be the whole board
                    if self.on != self.n:
                        raise Contradiction
                else:
                    self.trail.append(("end", a, self.end[a]))
                    self.trail.append(("end", b, self.end[b]))
                    self.end[a], self.end[b] = b, a
                    if self.on + 1 != self.n:  # joining a and b now would close a short loop
                        for f in self.inc[a]:
                            if self.state[f] == -1 and b in (self.eu[f], self.ev[f]):
                                self.set(f, 0)
        self.queue += (u, v)

    def propagate(self):
        while self.queue:
            x = self.queue.pop()
            on = unknown = 0
            for e in self.inc[x]:
                on += self.state[e] == 1
                unknown += self.state[e] == -1
            if on > 2 or on + unknown < 2:
                raise Contradiction
            if unknown and (on == 2 or on + unknown == 2):
                val = 0 if on == 2 else 1
                for e in self.inc[x]:
                    if self.state[e] == -1:
                        self.set(e, val)

    def undo(self, mark):
        self.queue.clear()
        while len(self.trail) > mark:
            t = self.trail.pop()
            if t[0] == "edge":
                self.state[t[1]] = -1
            elif t[0] == "on":
                self.on -= 1
            else:
                self.end[t[1]] = t[2]

    def search(self):
        """Depth-first search over unknown edges until every tile has its two edges."""
        if -1 not in self.state:
            return self.on == self.n
        e = self.state.index(-1)
        for val in (1, 0):
            mark = len(self.trail)
            try:
                self.set(e, val)
                self.propagate()
                if self.search():
                    return True
            except Contradiction:
                pass
            self.undo(mark)
        return False

    def print_time(self):
        total = 0
        for i, (r, c) in enumerate(self.pos):
            if all(self.state[e] != -1 for e in self.inc[i]):
                mask = 0
                for e in self.inc[i]:
                    if self.state[e] == 1:
                        mask |= self.direction(e, i)
                total += COST[BY_MASK[mask]] * (1 + r + 1000 * c)
        return total


def main():
    grid = [l for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().splitlines() if l]
    print(Board(grid, loop=False).print_time())
    full = Board(grid, loop=True)
    if not full.search():
        raise Contradiction("no single loop")
    print(full.print_time())


main()
