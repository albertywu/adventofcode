# Day 23: 50 Intcode NICs stepped round-robin (-1 when a NIC has no input). Packets to 255 go to the NAT;
# when a whole round has no traffic the network is idle and the NAT resends its last packet to address 0.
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
nics = [VM(prog) for _ in range(50)]
for i, n in enumerate(nics): n.inp.append(i)
nat = None; first = None; last_sent = None
while True:
    active = False
    for n in nics:
        had_input = bool(n.inp)
        if not had_input: n.inp.append(-1)
        n.run()
        if had_input or n.out: active = True
        for j in range(0, len(n.out), 3):
            dest, x, y = n.out[j:j + 3]
            if dest == 255:
                nat = (x, y)
                if first is None: first = y; print(first)
            else: nics[dest].inp.extend((x, y))
        n.out.clear()
    if not active and nat:
        if nat[1] == last_sent: print(nat[1]); break
        last_sent = nat[1]; nics[0].inp.extend(nat)
