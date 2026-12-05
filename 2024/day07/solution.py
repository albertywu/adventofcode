# Day 7: DFS over left-to-right operator choices (+, *, and || for part 2), pruning once the value exceeds the target.
import sys
rows = []
for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    if l.strip():
        t, n = l.split(":")
        rows.append((int(t), list(map(int, n.split()))))

def ok(t, n, i, cur, cat):
    if cur > t: return False
    if i == len(n): return cur == t
    return (ok(t, n, i + 1, cur + n[i], cat) or ok(t, n, i + 1, cur * n[i], cat)
            or (cat and ok(t, n, i + 1, int(str(cur) + str(n[i])), cat)))

print(sum(t for t, n in rows if ok(t, n, 1, n[0], False)))
print(sum(t for t, n in rows if ok(t, n, 1, n[0], True)))
