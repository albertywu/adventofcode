# Sort records, build per-guard minute histograms of sleep, then pick by total sleep (1) and by peak minute (2).
import sys
lines = sorted(l for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().splitlines() if l)
hist = {}
guard = start = 0
for l in lines:
    minute = int(l[15:17])
    if "#" in l:
        guard = int(l.split("#")[1].split()[0])
        hist.setdefault(guard, [0] * 60)
    elif "falls" in l:
        start = minute
    else:
        for m in range(start, minute):
            hist[guard][m] += 1
g = max(hist, key=lambda k: sum(hist[k]))
print(g * hist[g].index(max(hist[g])))
g = max(hist, key=lambda k: max(hist[k]))
print(g * hist[g].index(max(hist[g])))
