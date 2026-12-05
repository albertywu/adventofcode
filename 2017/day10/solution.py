# Knot hash: p1 = one round on comma-separated lengths; p2 = 64 rounds on ASCII bytes + suffix, xor-densed to hex.
import sys

def rounds(lengths, n):
    lst = list(range(256)); pos = skip = 0
    for _ in range(n):
        for l in lengths:
            idx = [(pos + i) % 256 for i in range(l)]
            vals = [lst[i] for i in idx][::-1]
            for i, v in zip(idx, vals):
                lst[i] = v
            pos = (pos + l + skip) % 256
            skip += 1
    return lst

raw = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()
l = rounds([int(x) for x in raw.split(",")], 1)
print(l[0] * l[1])
sparse = rounds([ord(c) for c in raw] + [17, 31, 73, 47, 23], 64)
out = ""
for i in range(16):
    x = 0
    for v in sparse[i * 16:(i + 1) * 16]:
        x ^= v
    out += "%02x" % x
print(out)
