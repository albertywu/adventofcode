# Assembunny interpreter with tgl; a peephole fuses the cpy/inc/dec/jnz multiply loop so a=12 runs instantly.
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
prog = [l.split() for l in open(path).read().strip().split("\n")]

def run(prog, a):
    prog = [list(i) for i in prog]
    reg = {"a": a, "b": 0, "c": 0, "d": 0}
    val = lambda x: reg[x] if x in reg else int(x)
    pc = 0
    while 0 <= pc < len(prog):
        op = prog[pc]
        o = op[0]
        if o == "cpy" and fuse(prog, pc, reg):
            pc += 6
            continue
        if o == "cpy":
            if op[2] in reg:
                reg[op[2]] = val(op[1])
        elif o == "inc":
            if op[1] in reg:
                reg[op[1]] += 1
        elif o == "dec":
            if op[1] in reg:
                reg[op[1]] -= 1
        elif o == "jnz":
            if val(op[1]) != 0:
                pc += val(op[2])
                continue
        elif o == "tgl":
            t = pc + val(op[1])
            if 0 <= t < len(prog):
                ins = prog[t]
                if len(ins) == 2:
                    ins[0] = "dec" if ins[0] == "inc" else "inc"
                else:
                    ins[0] = "cpy" if ins[0] == "jnz" else "jnz"
        pc += 1
    return reg["a"]

def fuse(prog, pc, reg):
    """cpy X C; inc A; dec C; jnz C -2; dec D; jnz D -5  =>  A += X*D, C = D = 0."""
    w = prog[pc:pc + 6]
    if len(w) < 6 or [i[0] for i in w] != ["cpy", "inc", "dec", "jnz", "dec", "jnz"]:
        return False
    x, c = w[0][1], w[0][2]
    a, d = w[1][1], w[4][1]
    if not (w[2][1] == c and w[3][1:] == [c, "-2"] and w[5][1:] == [d, "-5"]):
        return False
    if not (a in reg and c in reg and d in reg and len({a, c, d}) == 3 and x != d):
        return False
    reg[a] += (reg[x] if x in reg else int(x)) * reg[d]
    reg[c] = 0
    reg[d] = 0
    return True

print(run(prog, 7))
print(run(prog, 12))
