# Part 1: lines with no repeated word. Part 2: no two words that are anagrams (compare sorted letters).
import sys
lines = [l.split() for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()]
def ok(words):
    return len(set(words)) == len(words)
print(sum(ok(w) for w in lines))
print(sum(ok(["".join(sorted(x)) for x in w]) for w in lines))
