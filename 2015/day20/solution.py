# Sieve: each elf adds presents to its multiples; find first house reaching target.
import sys
t = int(open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read())

def solve(per, limit):
    n = t // per + 1
    h = [0] * (n + 1)
    for e in range(1, n + 1):
        end = n if limit is None else min(n, e * limit)
        for k in range(e, end + 1, e):
            h[k] += e * per
    return next(i for i in range(1, n + 1) if h[i] >= t)

print(solve(10, None))
print(solve(11, 50))
