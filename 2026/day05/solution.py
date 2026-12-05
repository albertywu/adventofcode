# Day 5: BFS over microwave display values. Part 1: everything within 3 presses; part 2: closure with a 4-digit cap.
import re
import sys


def press(v, b):
    if b == "oct":
        return int(oct(v)[2:])
    if b == "bksp":
        return int(str(v)[:-1] or 0)
    if b[0] == "*":
        return v * int(b[1:])
    if b[0] == "/":
        return v // int(b[1:])
    if "->" in b:
        a, c = b.split("->")
        return int(str(v).replace(a, c))
    return int(b) if v == 0 else int(str(v) + b)


buttons = re.findall(r"\[([^\]]+)\]", open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read())

seen = cur = {0}
for _ in range(3):
    cur = {press(v, b) for v in cur for b in buttons}
    seen = seen | cur
print(sum(seen))

seen, todo = {0}, [0]
while todo:
    v = todo.pop()
    for b in buttons:
        w = press(v, b)
        if w > 9999:  # would exceed four digits: button does nothing
            continue
        if w not in seen:
            seen.add(w)
            todo.append(w)
print(sum(seen))
