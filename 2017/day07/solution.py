# Part 1: the root is the program nobody holds up. Part 2: walk down into the odd-weight subtree
# until its children are balanced; that node's weight must change by the difference of totals.
import re, sys
from collections import Counter
weight, kids = {}, {}
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    names = re.findall(r"[a-z]+", line)
    if not names:
        continue
    weight[names[0]] = int(re.search(r"\d+", line).group())
    kids[names[0]] = names[1:]
held = {c for cs in kids.values() for c in cs}
root = next(n for n in weight if n not in held)
total = {}
def tot(n):
    total[n] = weight[n] + sum(tot(c) for c in kids[n])
    return total[n]
tot(root)
def fix(n, want):
    """n's subtree total should be `want`; return the corrected weight of the faulty node."""
    counts = Counter(total[c] for c in kids[n])
    odd = [c for c in kids[n] if counts[total[c]] == 1]
    if len(counts) > 1 and len(kids[n]) > 2:
        good = next(t for t, k in counts.items() if k > 1)
        return fix(odd[0], good)
    return weight[n] + want - total[n]
# The root has no sibling to compare to, so start from its unbalanced child level.
def solve(n):
    counts = Counter(total[c] for c in kids[n])
    if len(counts) > 1:
        good = next(t for t, k in counts.items() if k > 1)
        odd = next(c for c in kids[n] if total[c] != good)
        return fix(odd, good)
print(root)
print(solve(root))
