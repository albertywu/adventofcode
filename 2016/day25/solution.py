# Assembunny interpreter with out; try a = 1, 2, ... and accept the first whose output alternates 0,1 until a machine state repeats.
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
prog = [l.split() for l in open(path).read().strip().split("\n")]

def signal_ok(a):
    reg = {"a": a, "b": 0, "c": 0, "d": 0}
    val = lambda x: reg[x] if x in reg else int(x)
    pc, expect, seen = 0, 0, set()
    while 0 <= pc < len(prog):
        op = prog[pc]
        o = op[0]
        if o == "cpy":
            if op[2] in reg:
                reg[op[2]] = val(op[1])
        elif o == "inc":
            reg[op[1]] += 1
        elif o == "dec":
            reg[op[1]] -= 1
        elif o == "jnz":
            if val(op[1]) != 0:
                pc += val(op[2])
                continue
        elif o == "out":
            if val(op[1]) != expect:
                return False
            expect ^= 1
            state = (pc, *reg.values())
            if state in seen:
                return True  # same state again: the pattern repeats forever
            seen.add(state)
        pc += 1
    return False

a = 1
while not signal_ok(a):
    a += 1
print(a)
print("*")
