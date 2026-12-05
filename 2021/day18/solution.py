# Snailfish numbers as a flat list of [value, depth]; explode/split act on the list, magnitude collapses deepest pairs.
import sys

def parse(line):
    out, depth = [], 0
    for c in line:
        if c == "[": depth += 1
        elif c == "]": depth -= 1
        elif c.isdigit(): out.append([int(c), depth])
    return out

def reduce(n):
    while True:
        for i, (v, d) in enumerate(n):
            if d > 4:  # leftmost pair nested inside four pairs: n[i], n[i+1] both at depth d
                if i > 0: n[i - 1][0] += v
                if i + 2 < len(n): n[i + 2][0] += n[i + 1][0]
                n[i:i + 2] = [[0, d - 1]]
                break
        else:
            for i, (v, d) in enumerate(n):
                if v >= 10:
                    n[i:i + 1] = [[v // 2, d + 1], [v - v // 2, d + 1]]
                    break
            else:
                return n

def add(a, b):
    return reduce([[v, d + 1] for v, d in a + b])

def magnitude(n):
    n = [x[:] for x in n]
    while len(n) > 1:
        for i in range(len(n) - 1):
            if n[i][1] == n[i + 1][1]:
                n[i:i + 2] = [[3 * n[i][0] + 2 * n[i + 1][0], n[i][1] - 1]]
                break
    return n[0][0]

nums = [parse(l) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()]
total = nums[0]
for x in nums[1:]: total = add(total, x)
print(magnitude(total))
print(max(magnitude(add(a, b)) for i, a in enumerate(nums) for j, b in enumerate(nums) if i != j))
