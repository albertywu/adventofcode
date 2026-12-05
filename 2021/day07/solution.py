# Try every target position; cost is |d| (part 1) or d(d+1)/2 (part 2). Brute force is fast enough.
import sys
xs = [int(x) for x in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split(",")]
rng = range(min(xs), max(xs) + 1)
print(min(sum(abs(x - p) for x in xs) for p in rng))
print(min(sum(abs(x - p) * (abs(x - p) + 1) // 2 for x in xs) for p in rng))
