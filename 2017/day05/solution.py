# Simulate the jump maze. Part 1: offset always +1 after a jump; part 2: -1 if offset >= 3 else +1.
import sys
base = [int(l) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()]
def run(strange):
    j = base[:]
    pc = steps = 0
    while 0 <= pc < len(j):
        o = j[pc]
        j[pc] += -1 if strange and o >= 3 else 1
        pc += o
        steps += 1
    return steps
print(run(False))
print(run(True))
