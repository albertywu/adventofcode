# Eggnog: DP over (containers used, total liters); part 2 counts those using the fewest containers.
import sys
sizes = [int(l) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()]
N = 150
# ways[k][s] = number of subsets of k containers with total s
ways = [[0] * (N + 1) for _ in range(len(sizes) + 1)]
ways[0][0] = 1
for c in sizes:
    for k in range(len(sizes) - 1, -1, -1):
        for s in range(N - c, -1, -1):
            ways[k + 1][s + c] += ways[k][s]
print(sum(w[N] for w in ways))
print(next(w[N] for w in ways if w[N]))
