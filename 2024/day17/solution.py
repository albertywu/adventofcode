# Part 1: interpreter. Part 2: the program consumes A three bits per loop, so build A from the
# most significant octal digit down, keeping candidates whose output equals the program's tail.
import re, sys

path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
text = open(path).read()
A0, B0, C0 = (int(v) for v in re.findall(r"Register [ABC]: (\d+)", text))
prog = [int(v) for v in re.search(r"Program: ([\d,]+)", text).group(1).split(",")]

def run(a, b, c):
    out, ip = [], 0
    while ip + 1 < len(prog):
        op, arg = prog[ip], prog[ip + 1]
        combo = (0, 1, 2, 3, a, b, c, 0)[arg]
        ip += 2
        if op == 0: a >>= combo
        elif op == 1: b ^= arg
        elif op == 2: b = combo & 7
        elif op == 3:
            if a: ip = arg
        elif op == 4: b ^= c
        elif op == 5: out.append(combo & 7)
        elif op == 6: b = a >> combo
        else: c = a >> combo
    return out

print(",".join(map(str, run(A0, B0, C0))))

def search(a, i):
    if i < 0:
        return a
    for k in range(8):
        cand = a * 8 + k
        if cand and run(cand, B0, C0) == prog[i:]:
            r = search(cand, i - 1)
            if r is not None:
                return r
    return None

res = search(0, len(prog) - 1)
print(res if res is not None else -1)
