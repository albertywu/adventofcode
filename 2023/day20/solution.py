# Day 20: simulate pulses. Part 2: rx is fed by one conjunction; each of its inputs goes high on a fixed cycle, so answer = LCM of those first-high press counts.
import sys
from collections import deque
from math import lcm

mods, kind = {}, {}
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n"):
    name, outs = line.split(" -> ")
    t = name[0] if name[0] in "%&" else "b"
    name = name.lstrip("%&")
    mods[name] = outs.split(", ")
    kind[name] = t
inputs = {n: [] for n in kind}
for n, outs in mods.items():
    for o in outs: inputs.setdefault(o, []).append(n)

def run(presses, watch=()):
    state = {n: False for n in kind if kind[n] == "%"}
    mem = {n: {i: False for i in inputs[n]} for n in kind if kind[n] == "&"}
    counts = [0, 0]
    first = {}
    for press in range(1, presses + 1):
        q = deque([("button", "broadcaster", False)])
        while q:
            src, dst, high = q.popleft()
            counts[high] += 1
            if high and src in watch and src not in first: first[src] = press
            t = kind.get(dst)
            if t == "b": out = high
            elif t == "%":
                if high: continue
                state[dst] = not state[dst]; out = state[dst]
            elif t == "&":
                mem[dst][src] = high
                out = not all(mem[dst].values())
            else: continue
            for o in mods[dst]: q.append((dst, o, out))
    return counts, first

c, _ = run(1000)
print(c[0] * c[1])
feeder = inputs["rx"][0]
watch = set(inputs[feeder])
_, first = run(100000, watch)
print(lcm(*first.values()))
