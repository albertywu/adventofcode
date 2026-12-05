# Per column, the most common letter (part 1) and least common letter (part 2).
import sys
from collections import Counter
lines = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
cols = [Counter(c) for c in zip(*lines)]
print("".join(c.most_common()[0][0] for c in cols))
print("".join(c.most_common()[-1][0] for c in cols))
