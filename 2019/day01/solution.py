# Fuel = mass//3-2; part 2 repeats on the fuel itself until non-positive.
import sys
ms = [int(x) for x in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()]
def fuel(m): return m // 3 - 2
def total(m):
    t = 0
    f = fuel(m)
    while f > 0:
        t += f; f = fuel(f)
    return t
print(sum(fuel(m) for m in ms))
print(sum(total(m) for m in ms))
