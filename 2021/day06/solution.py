# Keep a histogram of fish by timer (0..8); each day timer-0 fish reset to 6 and spawn an equal number of 8s.
import sys
t = [0] * 9
for x in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split(","):
    t[int(x)] += 1

def after(days):
    c = t[:]
    for _ in range(days):
        z = c.pop(0)
        c[6] += z
        c.append(z)
    return sum(c)

print(after(80))
print(after(256))
