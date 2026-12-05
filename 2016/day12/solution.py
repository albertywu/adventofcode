# Straightforward assembunny interpreter; part 2 starts with register c = 1.
import sys
prog = [l.split() for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().splitlines()]
def run(c0):
    r = {"a": 0, "b": 0, "c": c0, "d": 0}
    val = lambda x: r[x] if x in r else int(x)
    pc = 0
    while 0 <= pc < len(prog):
        op, *a = prog[pc]
        if op == "cpy": r[a[1]] = val(a[0])
        elif op == "inc": r[a[0]] += 1
        elif op == "dec": r[a[0]] -= 1
        elif op == "jnz" and val(a[0]) != 0:
            pc += val(a[1]); continue
        pc += 1
    return r["a"]
print(run(0))
print(run(1))
