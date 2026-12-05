# Day 5: push seed intervals through each mapping stage, splitting intervals at mapping-range boundaries.
import sys
blocks = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n\n")
seeds = list(map(int, blocks[0].split(":")[1].split()))
maps = [[tuple(map(int, l.split())) for l in b.splitlines()[1:]] for b in blocks[1:]]

def solve(intervals):  # list of (start, end) half-open
    for m in maps:
        out = []
        for lo, hi in intervals:
            for dst, src, n in m:
                a, b = max(lo, src), min(hi, src + n)
                if a < b:
                    out.append((a - src + dst, b - src + dst))
            # portions not covered by any rule map to themselves
            cur = [(lo, hi)]
            for dst, src, n in m:
                nxt = []
                for x, y in cur:
                    if y <= src or x >= src + n: nxt.append((x, y)); continue
                    if x < src: nxt.append((x, src))
                    if y > src + n: nxt.append((src + n, y))
                cur = nxt
            out += cur
        intervals = out
    return min(lo for lo, _ in intervals)

print(solve([(s, s + 1) for s in seeds]))
print(solve([(seeds[i], seeds[i] + seeds[i + 1]) for i in range(0, len(seeds), 2)]))
