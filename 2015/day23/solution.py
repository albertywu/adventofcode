# Straightforward interpreter for the two-register machine; part 2 starts with a=1. Prints register b.
import sys
prog = [l.replace(",", "").split() for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().splitlines()]

def run(a):
    r = {"a": a, "b": 0}
    pc = 0
    while 0 <= pc < len(prog):
        op, *args = prog[pc]
        off = 1
        if op == "hlf": r[args[0]] //= 2
        elif op == "tpl": r[args[0]] *= 3
        elif op == "inc": r[args[0]] += 1
        elif op == "jmp": off = int(args[0])
        elif op == "jie":
            if r[args[0]] % 2 == 0: off = int(args[1])
        elif op == "jio":
            if r[args[0]] == 1: off = int(args[1])
        pc += off
    return r["b"]

print(run(0))
print(run(1))
