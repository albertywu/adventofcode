# Part 1: run the coprocessor program and count mul. Part 2: the program counts composites in b, b+step, ..., c;
# run the init prefix with a=1 to get b and c, read the step from the loop's "sub b -N", then count them directly.
import sys

path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
prog = [l.split() for l in open(path) if l.strip()]

def val(regs, x):
    return regs[x] if x.isalpha() else int(x)

def run(regs, stop_pc=None):
    pc = muls = 0
    while 0 <= pc < len(prog):
        if pc == stop_pc:
            break
        op, x, y = prog[pc]
        if op == "set":
            regs[x] = val(regs, y)
        elif op == "sub":
            regs[x] -= val(regs, y)
        elif op == "mul":
            regs[x] *= val(regs, y)
            muls += 1
        elif op == "jnz" and val(regs, x) != 0:
            pc += val(regs, y)
            continue
        pc += 1
    return muls

print(run(dict.fromkeys("abcdefgh", 0)))

regs = dict.fromkeys("abcdefgh", 0)
regs["a"] = 1
run(regs, stop_pc=8)  # the outer loop starts at "set f 1"
b, c = regs["b"], regs["c"]
step = -int(prog[-2][2])  # "sub b -17" just before the final jump back

def composite(n):
    d = 2
    while d * d <= n:
        if n % d == 0:
            return True
        d += 1
    return False

print(sum(composite(n) for n in range(b, c + 1, step)))
