# Opcode machine with a bound instruction pointer. Part 1: run the program to halt.
# Part 2: with r0=1 the program first computes a big target number into a register (init code),
# then loops to sum its divisors. Run until the main loop is entered (ip back at 1), take the
# largest register as the target, and sum its divisors directly.
import sys


def execute(op, a, b, c, r):
    if op == 'addr': r[c] = r[a] + r[b]
    elif op == 'addi': r[c] = r[a] + b
    elif op == 'mulr': r[c] = r[a] * r[b]
    elif op == 'muli': r[c] = r[a] * b
    elif op == 'banr': r[c] = r[a] & r[b]
    elif op == 'bani': r[c] = r[a] & b
    elif op == 'borr': r[c] = r[a] | r[b]
    elif op == 'bori': r[c] = r[a] | b
    elif op == 'setr': r[c] = r[a]
    elif op == 'seti': r[c] = a
    elif op == 'gtir': r[c] = int(a > r[b])
    elif op == 'gtri': r[c] = int(r[a] > b)
    elif op == 'gtrr': r[c] = int(r[a] > r[b])
    elif op == 'eqir': r[c] = int(a == r[b])
    elif op == 'eqri': r[c] = int(r[a] == b)
    elif op == 'eqrr': r[c] = int(r[a] == r[b])


def run(prog, ipreg, r0, stop_at_loop):
    r = [r0, 0, 0, 0, 0, 0]
    ip = 0
    steps = 0
    while 0 <= ip < len(prog):
        if stop_at_loop and ip == 1 and steps > 1:
            return r
        r[ipreg] = ip
        op, a, b, c = prog[ip]
        execute(op, a, b, c, r)
        ip = r[ipreg] + 1
        steps += 1
    return r


def main():
    lines = open(sys.argv[1] if len(sys.argv) > 1 else 'input.txt').read().split('\n')
    ipreg = int(lines[0].split()[1])
    prog = []
    for l in lines[1:]:
        if l.strip():
            p = l.split()
            prog.append((p[0], int(p[1]), int(p[2]), int(p[3])))
    print(run(prog, ipreg, 0, False)[0])
    n = max(run(prog, ipreg, 1, True))
    print(sum(d for d in range(1, n + 1) if n % d == 0))


main()
