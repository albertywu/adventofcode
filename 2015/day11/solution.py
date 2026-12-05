# Day 11: increment the password like a base-26 counter until it meets the three rules; part 2 = next after that.
import sys

def increment(p):
    p = list(p)
    i = len(p) - 1
    while True:
        if p[i] == "z":
            p[i] = "a"
            i -= 1
        else:
            p[i] = chr(ord(p[i]) + 1)
            return "".join(p)

def valid(p):
    if any(c in "iol" for c in p):
        return False
    if not any(ord(p[i]) + 1 == ord(p[i + 1]) and ord(p[i]) + 2 == ord(p[i + 2]) for i in range(len(p) - 2)):
        return False
    return len({p[i] for i in range(len(p) - 1) if p[i] == p[i + 1]}) >= 2

def next_password(p):
    p = increment(p)
    while not valid(p):
        p = increment(p)
    return p

p1 = next_password(open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip())
print(p1)
print(next_password(p1))
