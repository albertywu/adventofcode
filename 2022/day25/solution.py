# Day 25: convert SNAFU (balanced base 5, digits = - 0 1 2) to ints, sum, and convert the total back. Part 2 is the free star.
import sys

DIG = {"=": -2, "-": -1, "0": 0, "1": 1, "2": 2}
def from_snafu(s):
    n = 0
    for ch in s: n = n * 5 + DIG[ch]
    return n

def to_snafu(n):
    out = ""
    while n:
        n, r = divmod(n + 2, 5)
        out = "=-012"[r] + out
    return out or "0"

total = sum(from_snafu(l.strip()) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip())
print(to_snafu(total))
print("*")
