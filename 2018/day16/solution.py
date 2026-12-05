# Part 1: count samples matching >=3 of the 16 opcodes. Part 2: resolve opcode numbers by
# elimination over the samples, then run the test program and report register 0.
import re
import sys

NAMES = ['addr', 'addi', 'mulr', 'muli', 'banr', 'bani', 'borr', 'bori',
         'setr', 'seti', 'gtir', 'gtri', 'gtrr', 'eqir', 'eqri', 'eqrr']


def run(op, a, b, c, r):
    r = list(r)
    if op == 'addr': v = r[a] + r[b]
    elif op == 'addi': v = r[a] + b
    elif op == 'mulr': v = r[a] * r[b]
    elif op == 'muli': v = r[a] * b
    elif op == 'banr': v = r[a] & r[b]
    elif op == 'bani': v = r[a] & b
    elif op == 'borr': v = r[a] | r[b]
    elif op == 'bori': v = r[a] | b
    elif op == 'setr': v = r[a]
    elif op == 'seti': v = a
    elif op == 'gtir': v = int(a > r[b])
    elif op == 'gtri': v = int(r[a] > b)
    elif op == 'gtrr': v = int(r[a] > r[b])
    elif op == 'eqir': v = int(a == r[b])
    elif op == 'eqri': v = int(r[a] == b)
    else: v = int(r[a] == r[b])
    r[c] = v
    return r


def main():
    lines = open(sys.argv[1] if len(sys.argv) > 1 else 'input.txt').read().split('\n')
    samples = []
    i = 0
    while i < len(lines) and lines[i].startswith('Before'):
        before = list(map(int, re.findall(r'\d+', lines[i])))
        ins = list(map(int, lines[i + 1].split()))
        after = list(map(int, re.findall(r'\d+', lines[i + 2])))
        samples.append((before, ins, after))
        i += 4
    program = [list(map(int, l.split())) for l in lines[i:] if l.strip()]

    cands = []
    p1 = 0
    possible = {n: set(NAMES) for n in range(16)}
    for before, (n, a, b, c), after in samples:
        ok = {nm for nm in NAMES if run(nm, a, b, c, before) == after}
        if len(ok) >= 3:
            p1 += 1
        possible[n] &= ok
    mapping = {}
    while len(mapping) < 16:
        n, nm = next((n, next(iter(s))) for n, s in possible.items() if len(s) == 1 and n not in mapping)
        mapping[n] = nm
        for s in possible.values():
            s.discard(nm)
    regs = [0, 0, 0, 0]
    for n, a, b, c in program:
        regs = run(mapping[n], a, b, c, regs)
    print(p1)
    print(regs[0])


main()
