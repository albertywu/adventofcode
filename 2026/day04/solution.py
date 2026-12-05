# Day 4: smallest period p such that, within each residue class mod p, all non-'?' characters agree.
# Part 1 sums the period of every line; part 2 takes the period of all lines joined.
import sys


def period(s):
    for p in range(1, len(s) + 1):
        if all(len({s[i] for i in range(k, len(s), p)} - {"?"}) <= 1 for k in range(p)):
            return p


text = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read()
print(sum(period(l.strip()) for l in text.split("\n") if l.strip()))
print(period("".join(text.split())))
