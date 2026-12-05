# Sort and merge blocked ranges; first gap is part 1, total gap size is part 2.
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
rs = sorted(tuple(map(int, l.split("-"))) for l in open(path).read().split())
nxt, allowed, first = 0, 0, None
for lo, hi in rs:
    if lo > nxt:
        if first is None:
            first = nxt
        allowed += lo - nxt
    nxt = max(nxt, hi + 1)
MAX = 2**32
if nxt < MAX:
    if first is None:
        first = nxt
    allowed += MAX - nxt
print(first)
print(allowed)
