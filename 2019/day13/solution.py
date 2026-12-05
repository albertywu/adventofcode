# Day 13: Intcode arcade. Part 1 counts block tiles drawn; part 2 plays with the paddle chasing the ball.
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

def play(prog, quarters):
    vm = VM(prog)
    if quarters: vm.m[0] = 2
    screen = {}; score = 0; ball = paddle = 0
    while True:
        vm.run()
        for i in range(0, len(vm.out), 3):
            x, y, t = vm.out[i:i + 3]
            if x == -1 and y == 0: score = t
            else:
                screen[(x, y)] = t
                if t == 3: paddle = x
                elif t == 4: ball = x
        vm.out.clear()
        if vm.halted: return screen, score
        vm.inp.append((ball > paddle) - (ball < paddle))

prog = [int(x) for x in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split(",")]
print(sum(1 for t in play(prog, False)[0].values() if t == 2))
print(play(prog, True)[1])
