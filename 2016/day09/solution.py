# Decompressed length without expanding: v1 skips marker data, v2 recurses into repeated data.
import re, sys
s = "".join(open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split())
def length(s, recurse):
    i = n = 0
    while i < len(s):
        m = re.match(r"\((\d+)x(\d+)\)", s[i:])
        if m:
            ln, rep = int(m[1]), int(m[2])
            i += m.end()
            n += rep * (length(s[i:i + ln], True) if recurse else ln)
            i += ln
        else:
            n += 1; i += 1
    return n
print(length(s, False))
print(length(s, True))
