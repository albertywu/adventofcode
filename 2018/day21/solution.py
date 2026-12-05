# The input program is a hash loop that halts once r0 equals r3 at the single `eqrr 3 0 1` check
# (the only use of r0). Decompiled, with constants read from the input (seed = instruction 7,
# multiplier = instruction 11), each round is:
#   r4 = r3 | 65536; r3 = seed
#   repeat: r3 = ((r3 + (r4 & 255)) & 0xFFFFFF) * mult & 0xFFFFFF; stop if r4 < 256; r4 >>= 8
# The instruction 17-27 loop is just r4 //= 256, so it is replaced by a shift.
# Part 1: r3 at the first check (halts fastest). Part 2: last new r3 before the values repeat
# (halts after the most steps).
import sys


def main():
    lines = open(sys.argv[1] if len(sys.argv) > 1 else 'input.txt').read().split('\n')
    prog = [l.split() for l in lines[1:] if l.strip()]
    assert prog[7][0] == 'seti' and prog[11][0] == 'muli' and prog[28][0] == 'eqrr'
    seed, mult = int(prog[7][1]), int(prog[11][2])
    r3 = 0
    seen = set()
    first = last = None
    while True:
        r4 = r3 | 65536
        r3 = seed
        while True:
            r3 = (((r3 + (r4 & 255)) & 0xFFFFFF) * mult) & 0xFFFFFF
            if r4 < 256:
                break
            r4 >>= 8
        if first is None:
            first = r3
        if r3 in seen:
            break
        seen.add(r3)
        last = r3
    print(first)
    print(last)


main()
