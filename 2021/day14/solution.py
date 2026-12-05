# Track counts of adjacent pairs instead of the polymer; each step maps pair AB -> AC and CB.
import sys
from collections import Counter

def solve(template, rules, steps):
    pairs = Counter(zip(template, template[1:]))
    for _ in range(steps):
        nxt = Counter()
        for (a, b), n in pairs.items():
            c = rules[a + b]
            nxt[(a, c)] += n
            nxt[(c, b)] += n
        pairs = nxt
    letters = Counter()
    for (a, _), n in pairs.items(): letters[a] += n
    letters[template[-1]] += 1
    return max(letters.values()) - min(letters.values())

head, body = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip().split("\n\n")
rules = dict(l.split(" -> ") for l in body.split("\n"))
print(solve(head, rules, 10))
print(solve(head, rules, 40))
