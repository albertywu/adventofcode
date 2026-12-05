# Redistribute the fullest bank (first on ties) until a configuration repeats.
# Part 1: steps until the first repeat; part 2: length of the cycle.
import sys
b = list(map(int, open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()))
seen = {}
step = 0
while tuple(b) not in seen:
    seen[tuple(b)] = step
    i = b.index(max(b))
    n, b[i] = b[i], 0
    for k in range(1, n + 1):
        b[(i + k) % len(b)] += 1
    step += 1
print(step)
print(step - seen[tuple(b)])
