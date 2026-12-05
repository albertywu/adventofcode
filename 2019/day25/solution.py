# Day 25: text adventure on Intcode. DFS-explore the ship picking up every safe item, walk to the Security
# Checkpoint, then try item subsets (Gray-code order, one drop/take per step) until the floor lets us through.
import sys, re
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
BAD = {"infinite loop", "giant electromagnet", "molten lava", "escape pod", "photons"}
OPPOSITE = {"north": "south", "south": "north", "east": "west", "west": "east"}
vm = VM(prog)

def send(cmd=None):
    if cmd is not None: vm.inp.extend(map(ord, cmd + "\n"))
    vm.run()
    text = "".join(map(chr, vm.out)); vm.out.clear()
    return text

def parse(text):
    name = re.findall(r"== (.*) ==", text)[-1]
    def listing(header):
        m = re.search(header + r":\n((?:- .*\n?)+)", text)
        return [l[2:] for l in m.group(1).strip().split("\n")] if m else []
    return name, listing("Doors here lead"), listing("Items here")

inventory = set(); visited = set(); checkpoint_path = None; exit_dir = None

def explore(text, path, came_from):
    global checkpoint_path, exit_dir
    name, doors, items = parse(text)
    visited.add(name)
    if name == "Security Checkpoint":
        checkpoint_path = list(path)
        exit_dir = next(d for d in doors if d != came_from)
        return
    for item in items:
        if item not in BAD: send("take " + item); inventory.add(item)
    for d in doors:
        if d == came_from: continue
        nxt = send(d)
        if parse(nxt)[0] not in visited or parse(nxt)[0] == "Security Checkpoint":
            explore(nxt, path + [d], OPPOSITE[d])
        send(OPPOSITE[d])

first = send()
explore(first, [], None)
for d in checkpoint_path: send(d)

items = sorted(inventory)
held = set(items)
code = None
for i in range(2 ** len(items)):
    gray = i ^ (i >> 1)
    want = {items[j] for j in range(len(items)) if gray >> j & 1}
    for it in held - want: send("drop " + it)
    for it in want - held: send("take " + it)
    held = want
    out = send(exit_dir)
    m = re.search(r"typing (\d+) on the keypad", out)
    if m: code = m.group(1); break
print(code)
print("*")
