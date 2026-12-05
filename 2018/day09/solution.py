# Marble game on a deque rotated so the current marble sits at the right end; part 2 is 100x more marbles.
import re, sys
from collections import deque
players, last = map(int, re.findall(r"\d+", open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read())[:2])

def play(last):
    circle = deque([0])
    scores = [0] * players
    for m in range(1, last + 1):
        if m % 23 == 0:
            circle.rotate(7)
            scores[m % players] += m + circle.pop()
            circle.rotate(-1)
        else:
            circle.rotate(-1)
            circle.append(m)
    return max(scores)

print(play(last))
print(play(last * 100))
