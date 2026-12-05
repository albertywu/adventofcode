# Count stones per value in a dict; each blink maps counts to new values (order is irrelevant).
import sys
from collections import Counter

def blink(c):
    n = Counter()
    for v, k in c.items():
        s = str(v)
        if v == 0:
            n[1] += k
        elif len(s) % 2 == 0:
            h = len(s) // 2
            n[int(s[:h])] += k
            n[int(s[h:])] += k
        else:
            n[v * 2024] += k
    return n

def run(c, times):
    for _ in range(times):
        c = blink(c)
    return c

path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
c = Counter(int(x) for x in open(path).read().split())
c = run(c, 25)
print(sum(c.values()))
c = run(c, 50)
print(sum(c.values()))
