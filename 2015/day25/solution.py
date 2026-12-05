# Cell (r,c) is the n-th code along diagonals; code = 20151125 * 252533^(n-1) mod 33554393.
import re, sys
r, c = map(int, re.findall(r"\d+", open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read()))
d = r + c - 1
n = d * (d - 1) // 2 + c
print(20151125 * pow(252533, n - 1, 33554393) % 33554393)
print("*")
