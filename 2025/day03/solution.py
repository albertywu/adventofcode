# Greedy: pick the largest possible subsequence of k digits (k=2 for part 1) per bank.
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"

def best(line, k):
    out, start = 0, 0
    for i in range(k):
        end = len(line) - (k - i - 1)
        window = line[start:end]
        d = max(window)
        start += window.index(d) + 1
        out = out * 10 + int(d)
    return out

lines = open(path).read().split()
print(sum(best(l, 2) for l in lines))
print(sum(best(l, 12) for l in lines))
