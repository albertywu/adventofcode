# Day 9: part 1 first number that is not a sum of two of the previous 25; part 2 contiguous run summing to it (sliding window).
import sys
n = [int(x) for x in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()]
W = 25
def ok(i):
    prev = n[i - W:i]
    return any(n[i] - a in prev and n[i] - a != a for a in prev)
t = next(n[i] for i in range(W, len(n)) if not ok(i))
print(t)
lo, s = 0, 0
for hi in range(len(n)):
    s += n[hi]
    while s > t:
        s -= n[lo]
        lo += 1
    if s == t and hi > lo:
        print(min(n[lo:hi + 1]) + max(n[lo:hi + 1]))
        break
