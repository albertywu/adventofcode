# Day 22: every shuffle is a linear map x -> a*x + b (mod n) on card positions, and maps compose.
# Part 2 raises the map to the k-th power in closed form and inverts it (n is prime).
import sys

def shuffle(lines, n):
    a, b = 1, 0
    for line in lines:
        if line.startswith("deal into"): ma, mb = -1, -1
        elif line.startswith("cut"): ma, mb = 1, -int(line.split()[-1])
        else: ma, mb = int(line.split()[-1]), 0
        a, b = ma * a % n, (ma * b + mb) % n   # apply the new map after the existing one
    return a, b

lines = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().splitlines()
a, b = shuffle(lines, 10007)
print((a * 2019 + b) % 10007)

M, K = 119315717514047, 101741582076661
a, b = shuffle(lines, M)
ak = pow(a, K, M)
bk = b * (ak - 1) * pow(a - 1, -1, M) % M      # b * (a^k - 1) / (a - 1)
print((2020 - bk) * pow(ak, -1, M) % M)         # card c with a^k*c + bk == 2020
