# Apply the scramble ops directly; part 2 finds the unscrambled password by trying all permutations.
import sys
from itertools import permutations
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
ops = [l.split() for l in open(path).read().strip().split("\n")]

def scramble(s, ops=ops):
    s = list(s)
    n = len(s)
    for o in ops:
        if o[0] == "swap" and o[1] == "position":
            x, y = int(o[2]), int(o[5])
            s[x], s[y] = s[y], s[x]
        elif o[0] == "swap":
            x, y = s.index(o[2]), s.index(o[5])
            s[x], s[y] = s[y], s[x]
        elif o[0] == "rotate" and o[1] in ("left", "right"):
            k = int(o[2]) % n
            if o[1] == "left":
                k = (n - k) % n
            s = s[n - k:] + s[:n - k]
        elif o[0] == "rotate":
            i = s.index(o[6])
            k = (1 + i + (i >= 4)) % n
            s = s[n - k:] + s[:n - k]
        elif o[0] == "reverse":
            x, y = int(o[2]), int(o[4])
            s[x:y + 1] = s[x:y + 1][::-1]
        else:  # move
            x, y = int(o[2]), int(o[5])
            c = s.pop(x)
            s.insert(y, c)
    return "".join(s)

print(scramble("abcdefgh"))
for p in permutations("abcdefgh"):
    if scramble(p) == "fbgdceah":
        print("".join(p))
        break
