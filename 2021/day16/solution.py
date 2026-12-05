# Recursive-descent parse of the BITS bitstream; returns (version sum, value) per packet.
import sys

def parse(bits, pos):
    version = int(bits[pos:pos + 3], 2); type_id = int(bits[pos + 3:pos + 6], 2); pos += 6
    if type_id == 4:
        value = 0
        while True:
            group = bits[pos:pos + 5]; pos += 5
            value = value * 16 + int(group[1:], 2)
            if group[0] == "0": break
        return version, value, pos
    subs = []
    if bits[pos] == "0":
        end = pos + 16 + int(bits[pos + 1:pos + 16], 2); pos += 16
        while pos < end:
            v, val, pos = parse(bits, pos); subs.append((v, val))
    else:
        count = int(bits[pos + 1:pos + 12], 2); pos += 12
        for _ in range(count):
            v, val, pos = parse(bits, pos); subs.append((v, val))
    vals = [s[1] for s in subs]
    if type_id == 0: value = sum(vals)
    elif type_id == 1:
        value = 1
        for x in vals: value *= x
    elif type_id == 2: value = min(vals)
    elif type_id == 3: value = max(vals)
    elif type_id == 5: value = int(vals[0] > vals[1])
    elif type_id == 6: value = int(vals[0] < vals[1])
    else: value = int(vals[0] == vals[1])
    return version + sum(s[0] for s in subs), value, pos

hexdata = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()
bits = "".join(format(int(c, 16), "04b") for c in hexdata)
version_sum, value, _ = parse(bits, 0)
print(version_sum)
print(value)
