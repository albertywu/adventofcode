# Day 4: brute-force the smallest number so md5(key + number) starts with 5 (then 6) hex zeros.
import hashlib, sys
key = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().encode()

def mine(prefix, start=1):
    n = start
    while not hashlib.md5(key + str(n).encode()).hexdigest().startswith(prefix):
        n += 1
    return n

p1 = mine("00000")
print(p1)
print(mine("000000", p1))
