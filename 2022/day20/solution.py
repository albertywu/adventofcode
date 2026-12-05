# Day 20: mix a circular list by moving each original element by its value (mod n-1) in original order.
import sys

nums = [int(l) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()]

def grove(key, rounds):
    vals = [v * key for v in nums]
    order = list(range(len(vals)))  # original indices in current circular order
    n = len(vals)
    for _ in range(rounds):
        for i in range(n):
            p = order.index(i)
            order.pop(p)
            order.insert((p + vals[i]) % (n - 1), i)
    z = order.index(vals.index(0))
    return sum(vals[order[(z + k) % n]] for k in (1000, 2000, 3000))

print(grove(1, 1))
print(grove(811589153, 10))
