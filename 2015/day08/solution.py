# Day 8: part 1 = code length minus decoded length; part 2 = re-encoded length minus code length.
import sys

def decoded_len(s):
    body, i, n = s[1:-1], 0, 0
    while i < len(body):
        if body[i] == "\\":
            i += 4 if body[i + 1] == "x" else 2
        else:
            i += 1
        n += 1
    return n

lines = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
print(sum(len(s) - decoded_len(s) for s in lines))
print(sum(2 + s.count('"') + s.count("\\") for s in lines))
