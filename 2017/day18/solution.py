# Part 1: run one program until the first non-zero rcv. Part 2: run two programs (p = 0/1) with message queues until both block.
import sys
from collections import deque
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
prog = [l.split() for l in open(path) if l.strip()]

class Prog:
    def __init__(self, pid):
        self.reg = {"p": pid}
        self.pc = 0
        self.q = deque()
        self.sent = 0

    def val(self, s):
        return self.reg.get(s, 0) if s.isalpha() else int(s)

    def run(self, out, part1=False):
        """Run until blocked/terminated; returns the recovered frequency in part-1 mode."""
        last = None
        while 0 <= self.pc < len(prog):
            op, *a = prog[self.pc]
            if op == "snd":
                last = self.val(a[0]); out.append(last); self.sent += 1
            elif op == "set": self.reg[a[0]] = self.val(a[1])
            elif op == "add": self.reg[a[0]] = self.val(a[0]) + self.val(a[1])
            elif op == "mul": self.reg[a[0]] = self.val(a[0]) * self.val(a[1])
            elif op == "mod": self.reg[a[0]] = self.val(a[0]) % self.val(a[1])
            elif op == "rcv":
                if part1:
                    if self.val(a[0]) != 0:
                        return last
                elif self.q:
                    self.reg[a[0]] = self.q.popleft()
                else:
                    return None
            elif op == "jgz" and self.val(a[0]) > 0:
                self.pc += self.val(a[1]); continue
            self.pc += 1
        return None

sounds = []
print(Prog(0).run(sounds, part1=True))
p0, p1 = Prog(0), Prog(1)
while True:
    n0, n1 = p0.sent, p1.sent
    p0.run(p1.q)
    p1.run(p0.q)
    if p0.sent == n0 and p1.sent == n1:
        break
print(p1.sent)
