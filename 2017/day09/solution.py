# Single-pass state machine. Part 1: sum of group depths; part 2: non-cancelled characters inside garbage.
import sys
s = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()
depth = score = garbage = 0
in_garbage = skip = False
for ch in s:
    if skip:
        skip = False
    elif ch == "!":
        skip = True
    elif in_garbage:
        if ch == ">":
            in_garbage = False
        else:
            garbage += 1
    elif ch == "<":
        in_garbage = True
    elif ch == "{":
        depth += 1
        score += depth
    elif ch == "}":
        depth -= 1
print(score)
print(garbage)
