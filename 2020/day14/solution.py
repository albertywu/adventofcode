# Emulate both decoders; v2 enumerates all submasks of the floating bits.
import sys, re
mem1, mem2 = {}, {}
ones = fl = zeros_keep = 0
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split("\n"):
    if line.startswith("mask"):
        m = line.split(" = ")[1]
        ones = int(m.replace("X", "0"), 2)
        fl = int(m.replace("1", "0").replace("X", "1"), 2)
    elif line:
        a, v = map(int, re.findall(r"\d+", line))
        mem1[a] = (v & fl) | ones
        base = (a | ones) & ~fl
        s = fl
        while True:
            mem2[base | s] = v
            if s == 0:
                break
            s = (s - 1) & fl
print(sum(mem1.values()))
print(sum(mem2.values()))
