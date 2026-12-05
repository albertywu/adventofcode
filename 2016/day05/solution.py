# Brute-force md5(door id + counter) for hashes starting with five zeros; part 1 reads the 6th hex digit in order,
# part 2 uses it as a position and the 7th digit as the character.
import hashlib, sys
did = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().encode()
base = hashlib.md5(did)
p1, p2, i = "", [None] * 8, 0
while None in p2:
    h = base.copy(); h.update(str(i).encode()); d = h.hexdigest(); i += 1
    if d.startswith("00000"):
        if len(p1) < 8: p1 += d[5]
        if d[5] in "01234567" and p2[int(d[5])] is None: p2[int(d[5])] = d[6]
print(p1)
print("".join(p2))
