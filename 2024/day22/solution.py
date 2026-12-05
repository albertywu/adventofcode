# Part 1: simulate 2000 steps. Part 2: per buyer, record the price at the first occurrence of each 4-change window; sum and take max.
import sys
MASK = (1 << 24) - 1

def step(x):
    x = ((x << 6) ^ x) & MASK
    x = (x >> 5) ^ x
    return ((x << 11) ^ x) & MASK

total = 0
sums = {}
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split():
    x = int(line)
    prices = [x % 10]
    for _ in range(2000):
        x = step(x)
        prices.append(x % 10)
    total += x
    seen = set()
    for i in range(4, len(prices)):
        key = (prices[i-3]-prices[i-4], prices[i-2]-prices[i-3], prices[i-1]-prices[i-2], prices[i]-prices[i-1])
        if key not in seen:
            seen.add(key)
            sums[key] = sums.get(key, 0) + prices[i]
print(total)
print(max(sums.values()))
