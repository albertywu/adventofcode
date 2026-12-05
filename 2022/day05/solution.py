# Parse stacks from the drawing (crate letters at column 1+4i), then apply moves one-by-one (p1) or in bulk (p2).
import re
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
top, moves = open(path).read().rstrip("\n").split("\n\n")
rows = top.split("\n")[:-1]
n = (len(rows[-1]) + 1) // 4
stacks = [[] for _ in range(n)]
for row in reversed(rows):
    for i in range(n):
        if 1 + 4 * i < len(row) and row[1 + 4 * i] != " ":
            stacks[i].append(row[1 + 4 * i])

def run(bulk):
    st = [s[:] for s in stacks]
    for m in moves.split("\n"):
        k, a, b = map(int, re.findall(r"\d+", m))
        chunk = st[a - 1][-k:]
        del st[a - 1][-k:]
        st[b - 1].extend(chunk if bulk else reversed(chunk))
    return "".join(s[-1] for s in st if s)

print(run(False))
print(run(True))
