# Part 1: per-column majority bit gives gamma, its complement epsilon. Part 2: repeatedly filter rows by the
# majority (ties -> 1) / minority (ties -> 0) bit of each column until one row remains.
import sys
rows = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
n = len(rows[0])

def common(rs, i):
    ones = sum(r[i] == "1" for r in rs)
    return "1" if 2 * ones >= len(rs) else "0"

gamma = int("".join(common(rows, i) for i in range(n)), 2)
print(gamma * (~gamma & ((1 << n) - 1)))

def rating(keep_common):
    rs = rows
    for i in range(n):
        if len(rs) == 1:
            break
        c = common(rs, i)
        rs = [r for r in rs if (r[i] == c) == keep_common]
    return int(rs[0], 2)

print(rating(True) * rating(False))
