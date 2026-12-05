# Day 17: read the camera view for intersections; trace the scaffold path as L/R/n tokens, split it into
# main + A/B/C routines (<= 20 chars each) by DFS, and feed them to the robot (memory[0] = 2).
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

prog = [int(x) for x in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split(",")]
vm = VM(prog); vm.run()
grid = "".join(map(chr, vm.out)).strip().split("\n")
H, W = len(grid), len(grid[0])
def at(x, y): return grid[y][x] if 0 <= x < W and 0 <= y < H else "."

print(sum(x * y for y in range(H) for x in range(W)
          if at(x, y) == "#" and all(at(x + dx, y + dy) == "#" for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))))

# trace the path
x, y = next((x, y) for y in range(H) for x in range(W) if grid[y][x] in "^v<>")
dx, dy = {"^": (0, -1), "v": (0, 1), "<": (-1, 0), ">": (1, 0)}[grid[y][x]]
tokens = []
while True:
    for turn, (ndx, ndy) in (("L", (dy, -dx)), ("R", (-dy, dx))):
        if at(x + ndx, y + ndy) == "#": break
    else: break
    dx, dy = ndx, ndy; n = 0
    while at(x + dx, y + dy) == "#": x += dx; y += dy; n += 1
    tokens += [turn, str(n)]

def compress(i, funcs, seq):
    if i == len(tokens): return seq, funcs
    if len(seq) >= 10: return None
    for k, f in enumerate(funcs):
        if tokens[i:i + len(f)] == f:
            r = compress(i + len(f), funcs, seq + "ABC"[k])
            if r: return r
    if len(funcs) < 3:
        for n in range(1, len(tokens) - i + 1):
            f = tokens[i:i + n]
            if len(",".join(f)) > 20: break
            r = compress(i + n, funcs + [f], seq + "ABC"[len(funcs)])
            if r: return r
    return None

seq, funcs = compress(0, [], "")
lines = [",".join(seq)] + [",".join(f) for f in funcs] + ["n"]
vm = VM(prog); vm.m[0] = 2
vm.inp.extend(ord(c) for c in "\n".join(lines) + "\n")
vm.run()
print(vm.out[-1])
