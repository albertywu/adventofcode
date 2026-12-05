# Memory game: array of last-spoken turn per number; run to turn 2020 and 30000000.
import sys
nums = list(map(int, open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split(",")))

def play(n):
    last = [0] * n
    for i, x in enumerate(nums[:-1]):
        last[x] = i + 1
    cur = nums[-1]
    for t in range(len(nums), n):
        nxt = t - last[cur] if last[cur] else 0
        last[cur] = t
        cur = nxt
    return cur

print(play(2020))
print(play(30000000))
