# Part 1: sum of changes. Part 2: loop the list, track seen running sums in a set.
import sys
nums = [int(x) for x in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()]
print(sum(nums))
seen, f = {0}, 0
while True:
    for n in nums:
        f += n
        if f in seen:
            print(f)
            sys.exit()
        seen.add(f)
