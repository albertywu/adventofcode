# Part 1: forward/down/up move position directly. Part 2: down/up change aim, forward also changes depth by aim*x.
import sys
cmds = [(l.split()[0], int(l.split()[1])) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()]
h = d = h2 = d2 = aim = 0
for c, x in cmds:
    if c == "forward":
        h += x; h2 += x; d2 += aim * x
    elif c == "down":
        d += x; aim += x
    else:
        d -= x; aim -= x
print(h * d)
print(h2 * d2)
