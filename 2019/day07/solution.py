# Five Intcode amps chained; try every phase permutation (0-4 plain chain, 5-9 feedback loop) and keep the max.
import sys
from itertools import permutations
from collections import deque


class Intcode:
    """Intcode computer: run() executes until halt or until it needs input that is not queued."""

    def __init__(self, prog):
        self.mem = list(prog)
        self.ip = 0
        self.rel = 0
        self.inputs = deque()
        self.outputs = []
        self.halted = False

    def _addr(self, n):
        """Address of the n-th parameter (1-based) of the current instruction."""
        mode = self.mem[self.ip] // 10 ** (n + 1) % 10
        a = self.ip + n
        if mode == 1:
            pass
        elif mode == 2:
            a = self.mem[a] + self.rel
        else:
            a = self.mem[a]
        if a >= len(self.mem):
            self.mem.extend([0] * (a + 1 - len(self.mem)))
        return a

    def run(self):
        m = self.mem
        while True:
            op = m[self.ip] % 100
            if op == 99:
                self.halted = True
                return
            if op in (1, 2, 7, 8):
                a, b, c = self._addr(1), self._addr(2), self._addr(3)
                m = self.mem
                x, y = m[a], m[b]
                m[c] = x + y if op == 1 else x * y if op == 2 else int(x < y) if op == 7 else int(x == y)
                self.ip += 4
            elif op == 3:
                if not self.inputs:
                    return
                a = self._addr(1)
                self.mem[a] = self.inputs.popleft()
                self.ip += 2
            elif op == 4:
                self.outputs.append(self.mem[self._addr(1)])
                self.ip += 2
            elif op in (5, 6):
                a, b = self._addr(1), self._addr(2)
                m = self.mem
                if (m[a] != 0) == (op == 5):
                    self.ip = m[b]
                else:
                    self.ip += 3
            elif op == 9:
                self.rel += self.mem[self._addr(1)]
                self.ip += 2
            else:
                raise ValueError(f"bad opcode {op} at {self.ip}")


prog = list(map(int, open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split(",")))


def thrust(phases):
    """Run the amps in a ring until the last one halts; return its final output."""
    amps = [Intcode(prog) for _ in phases]
    for amp, ph in zip(amps, phases):
        amp.inputs.append(ph)
    signal = 0
    while not amps[-1].halted:
        for amp in amps:
            amp.inputs.append(signal)
            amp.run()
            signal = amp.outputs.pop()
    return signal


print(max(thrust(p) for p in permutations(range(5))))
print(max(thrust(p) for p in permutations(range(5, 10))))
