# Reindeer race: closed-form distance for part 1; part 2 simulates second by second awarding leaders a point.
import sys, re
T = 2503
deer = [tuple(map(int, re.findall(r"\d+", l))) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()]

def dist(d, t):
    speed, fly, rest = d
    full, rem = divmod(t, fly + rest)
    return speed * (full * fly + min(rem, fly))

print(max(dist(d, T) for d in deer))
pts = [0] * len(deer)
for t in range(1, T + 1):
    ds = [dist(d, t) for d in deer]
    lead = max(ds)
    for i, x in enumerate(ds):
        if x == lead: pts[i] += 1
print(max(pts))
