# Two LCG generators (mod 2^31-1); part 2 filters A to multiples of 4 and B to multiples of 8.
import re, sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
a0, b0 = map(int, re.findall(r"\d+", open(path).read()))
M = 2147483647

def judge(a, b, pairs, ma, mb):
    count = 0
    for _ in range(pairs):
        a = a * 16807 % M
        while a & ma:
            a = a * 16807 % M
        b = b * 48271 % M
        while b & mb:
            b = b * 48271 % M
        count += (a & 0xFFFF) == (b & 0xFFFF)
    return count

print(judge(a0, b0, 40_000_000, 0, 0))
print(judge(a0, b0, 5_000_000, 3, 7))
