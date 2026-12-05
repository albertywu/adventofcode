# Part 1: direct simulation with the deterministic die. Part 2: memoized count of universes per (pos, score) state.
import sys
from functools import lru_cache
from itertools import product

text = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split("\n")
p1, p2 = (int(l.split(": ")[1]) for l in text if l)

pos, score, rolls, die, turn = [p1, p2], [0, 0], 0, 0, 0
while max(score) < 1000:
    move = 0
    for _ in range(3):
        die = die % 100 + 1; move += die
    rolls += 3
    pos[turn] = (pos[turn] + move - 1) % 10 + 1
    score[turn] += pos[turn]
    turn ^= 1
print(min(score) * rolls)

SUMS = [sum(r) for r in product((1, 2, 3), repeat=3)]

@lru_cache(None)
def wins(me, other, my_score, other_score):
    """Universes won by the player about to move vs. the other player."""
    total = [0, 0]
    for s in SUMS:
        np_ = (me + s - 1) % 10 + 1
        ns = my_score + np_
        if ns >= 21: total[0] += 1
        else:
            b, a = wins(other, np_, other_score, ns)
            total[0] += a; total[1] += b
    return tuple(total)

print(max(wins(p1, p2, 0, 0)))
