# Per keypad move, try horizontal-first and vertical-first (skipping the gap); memoised cost over N directional layers.
import sys
from functools import lru_cache

NUM = {c: (r, i) for r, row in enumerate(["789", "456", "123", " 0A"]) for i, c in enumerate(row)}
DIR = {c: (r, i) for r, row in enumerate([" ^A", "<v>"]) for i, c in enumerate(row)}

def moves(pad, a, b):
    (r1, c1), (r2, c2) = pad[a], pad[b]
    v = ("v" if r2 > r1 else "^") * abs(r2 - r1)
    h = (">" if c2 > c1 else "<") * abs(c2 - c1)
    gap = pad[" "]
    out = set()
    if (r1, c2) != gap: out.add(h + v + "A")   # horizontal first
    if (r2, c1) != gap: out.add(v + h + "A")   # vertical first
    return out

@lru_cache(None)
def cost(seq, depth):
    # presses needed on the human keypad to type seq on a directional pad `depth` layers above
    if depth == 0:
        return len(seq)
    return sum(min(cost(m, depth - 1) for m in moves(DIR, a, b)) for a, b in zip("A" + seq, seq))

def solve(codes, robots):
    total = 0
    for code in codes:
        n = sum(min(cost(m, robots) for m in moves(NUM, a, b)) for a, b in zip("A" + code, code))
        total += n * int(code[:-1])
    return total

codes = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
print(solve(codes, 2))
print(solve(codes, 25))
