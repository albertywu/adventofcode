# Part 1: count outputs of length 2,3,4,7 (digits 1,7,4,8). Part 2: a digit is identified by the sum, over its
# segments, of how often each segment appears among the 10 patterns (this score is unique per digit).
import sys
STD = ["abcefg", "cf", "acdeg", "acdfg", "bcdf", "abdfg", "abdefg", "acf", "abcdefg", "abcdfg"]
STD_FREQ = {c: sum(c in s for s in STD) for c in "abcdefg"}
SCORE = {sum(STD_FREQ[c] for c in s): d for d, s in enumerate(STD)}
p1 = p2 = 0
for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    if "|" not in l:
        continue
    pats, outs = (part.split() for part in l.split("|"))
    p1 += sum(len(o) in (2, 3, 4, 7) for o in outs)
    freq = {c: sum(c in p for p in pats) for c in "abcdefg"}
    v = 0
    for o in outs:
        v = v * 10 + SCORE[sum(freq[c] for c in o)]
    p2 += v
print(p1)
print(p2)
