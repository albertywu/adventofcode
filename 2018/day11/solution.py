# Summed-area table over the 300x300 power grid; check every square size for the maximum total.
import sys
serial = int(open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read())
N = 300
sat = [[0] * (N + 1) for _ in range(N + 1)]
for y in range(1, N + 1):
    for x in range(1, N + 1):
        rack = x + 10
        p = (rack * y + serial) * rack // 100 % 10 - 5
        sat[y][x] = p + sat[y - 1][x] + sat[y][x - 1] - sat[y - 1][x - 1]

def best(sizes):
    res = (-10**9, 0, 0, 0)
    for s in sizes:
        for y in range(s, N + 1):
            for x in range(s, N + 1):
                t = sat[y][x] - sat[y - s][x] - sat[y][x - s] + sat[y - s][x - s]
                if t > res[0]:
                    res = (t, x - s + 1, y - s + 1, s)
    return res

_, x, y, _ = best([3])
print(f"{x},{y}")
_, x, y, s = best(range(1, N + 1))
print(f"{x},{y},{s}")
