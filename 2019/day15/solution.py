# Day 15: BFS over the maze, cloning the Intcode VM per frontier cell; part 2 floods from the oxygen system.
import sys
from collections import deque
class VM:
    """Intcode VM: run() executes until halt or until input is needed."""
    def __init__(self, prog):
        self.m = list(prog); self.ip = 0; self.rb = 0
        self.inp = deque(); self.out = []; self.halted = False
    def clone(self):
        v = VM([]); v.m = list(self.m); v.ip = self.ip; v.rb = self.rb
        v.inp = deque(self.inp); v.out = list(self.out); v.halted = self.halted
        return v
    def rd(self, a):
        return self.m[a] if a < len(self.m) else 0
    def wr(self, a, v):
        if a >= len(self.m): self.m.extend([0] * (a + 1 - len(self.m)))
        self.m[a] = v
    def addr(self, i):
        mode = self.rd(self.ip) // (10 ** (i + 1)) % 10
        v = self.rd(self.ip + i)
        return v if mode == 0 else self.ip + i if mode == 1 else self.rb + v
    def run(self):
        while True:
            op = self.rd(self.ip) % 100
            if op == 99: self.halted = True; return
            if op == 1: self.wr(self.addr(3), self.rd(self.addr(1)) + self.rd(self.addr(2))); self.ip += 4
            elif op == 2: self.wr(self.addr(3), self.rd(self.addr(1)) * self.rd(self.addr(2))); self.ip += 4
            elif op == 3:
                if not self.inp: return
                self.wr(self.addr(1), self.inp.popleft()); self.ip += 2
            elif op == 4: self.out.append(self.rd(self.addr(1))); self.ip += 2
            elif op == 5: self.ip = self.rd(self.addr(2)) if self.rd(self.addr(1)) else self.ip + 3
            elif op == 6: self.ip = self.rd(self.addr(2)) if not self.rd(self.addr(1)) else self.ip + 3
            elif op == 7: self.wr(self.addr(3), int(self.rd(self.addr(1)) < self.rd(self.addr(2)))); self.ip += 4
            elif op == 8: self.wr(self.addr(3), int(self.rd(self.addr(1)) == self.rd(self.addr(2)))); self.ip += 4
            elif op == 9: self.rb += self.rd(self.addr(1)); self.ip += 2
            else: raise Exception("bad opcode %d at %d" % (op, self.ip))

DIRS = {1: (0, -1), 2: (0, 1), 3: (-1, 0), 4: (1, 0)}

prog = [int(x) for x in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split(",")]
start = (0, 0)
dist = {start: 0}; open_cells = {start}; oxygen = None
queue = deque([(start, VM(prog))])
while queue:
    pos, vm = queue.popleft()
    for cmd, (dx, dy) in DIRS.items():
        np = (pos[0] + dx, pos[1] + dy)
        if np in dist: continue
        v = vm.clone(); v.inp.append(cmd); v.out.clear(); v.run()
        r = v.out[0]
        if r == 0: dist[np] = -1; continue
        dist[np] = dist[pos] + 1; open_cells.add(np)
        if r == 2: oxygen = np
        queue.append((np, v))
print(dist[oxygen])

seen = {oxygen: 0}; q = deque([oxygen])
while q:
    p = q.popleft()
    for dx, dy in DIRS.values():
        n = (p[0] + dx, p[1] + dy)
        if n in open_cells and n not in seen: seen[n] = seen[p] + 1; q.append(n)
print(max(seen.values()))
