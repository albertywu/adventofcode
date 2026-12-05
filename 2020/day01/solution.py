# Day 1: find 2 / 3 entries summing to 2020 and multiply them (set lookup).
import sys
nums = [int(x) for x in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()]
s = set(nums)
p1 = next(a * (2020 - a) for a in nums if 2020 - a in s)
p2 = next(a * b * (2020 - a - b) for a in nums for b in nums if 2020 - a - b in s)
print(p1)
print(p2)
