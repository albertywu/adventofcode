# Brute force every ID in each range; check if the string is a block repeated twice (p1) or 2+ times (p2).
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
p1 = p2 = 0
for r in open(path).read().strip().split(","):
    a, b = map(int, r.split("-"))
    for n in range(a, b + 1):
        s = str(n)
        L = len(s)
        if L % 2 == 0 and s[:L // 2] == s[L // 2:]:
            p1 += n
        if any(L % k == 0 and s == s[:k] * (L // k) for k in range(1, L // 2 + 1)):
            p2 += n
print(p1)
print(p2)
