# Crab Combat with deques; part 2 is Recursive Combat with per-game seen-state set (repeat => player 1 wins).
import sys
from collections import deque
a, b = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n\n")
d1 = [int(x) for x in a.split("\n")[1:]]
d2 = [int(x) for x in b.split("\n")[1:]]

def score(d): return sum(i * c for i, c in enumerate(reversed(d), 1))

def play(d1, d2, recursive):
    d1, d2 = deque(d1), deque(d2)
    seen = set()
    while d1 and d2:
        if recursive:
            key = (tuple(d1), tuple(d2))
            if key in seen:
                return 1, d1
            seen.add(key)
        x, y = d1.popleft(), d2.popleft()
        if recursive and len(d1) >= x and len(d2) >= y:
            p1wins = play(list(d1)[:x], list(d2)[:y], True)[0] == 1
        else:
            p1wins = x > y
        if p1wins:
            d1.extend((x, y))
        else:
            d2.extend((y, x))
    return (1, d1) if d1 else (2, d2)

print(score(play(d1, d2, False)[1]))
print(score(play(d1, d2, True)[1]))
