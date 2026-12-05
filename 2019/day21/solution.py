# Day 21: springdroid. Jump when any of A,B,C is a hole and D is ground; in RUN mode also require that after
# landing we can step (E) or jump (H) again. Just feed these springscript programs to the Intcode VM.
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

JUMP = ["NOT A J", "NOT B T", "OR T J", "NOT C T", "OR T J", "AND D J"]
WALK = JUMP + ["WALK"]
RUN = JUMP + ["NOT E T", "NOT T T", "OR H T", "AND T J", "RUN"]

def hull_damage(script):
    vm = VM(prog)
    vm.inp.extend(ord(c) for c in "\n".join(script) + "\n")
    vm.run()
    if vm.out[-1] < 128:
        raise Exception("droid fell:\n" + "".join(map(chr, vm.out)))
    return vm.out[-1]

print(hull_damage(WALK))
print(hull_damage(RUN))
