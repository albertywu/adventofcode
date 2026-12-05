# Day 5: count strings passing two rule sets, checked with plain scans over adjacent characters.
import sys

def nice1(s):
    vowels = sum(c in "aeiou" for c in s)
    double = any(a == b for a, b in zip(s, s[1:]))
    bad = any(p in s for p in ("ab", "cd", "pq", "xy"))
    return vowels >= 3 and double and not bad

def nice2(s):
    pair = any(s[i:i + 2] in s[i + 2:] for i in range(len(s) - 1))
    sandwich = any(s[i] == s[i + 2] for i in range(len(s) - 2))
    return pair and sandwich

lines = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
print(sum(map(nice1, lines)))
print(sum(map(nice2, lines)))
