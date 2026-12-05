# Day 8: tiny VM (acc/jmp/nop). Part 1: acc at first repeated instruction. Part 2: flip one jmp/nop so it terminates.
import sys
prog = [(l.split()[0], int(l.split()[1])) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()]

def run(p):
    acc = pc = 0
    seen = set()
    while 0 <= pc < len(p) and pc not in seen:
        seen.add(pc)
        op, a = p[pc]
        if op == "acc":
            acc += a
            pc += 1
        elif op == "jmp":
            pc += a
        else:
            pc += 1
    return acc, pc == len(p)

print(run(prog)[0])
swap = {"jmp": "nop", "nop": "jmp"}
for i, (op, a) in enumerate(prog):
    if op in swap:
        acc, ok = run(prog[:i] + [(swap[op], a)] + prog[i + 1:])
        if ok:
            print(acc)
            break
