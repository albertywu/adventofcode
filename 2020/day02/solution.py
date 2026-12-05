# Day 2: parse "lo-hi c: pw"; part 1 counts letter occurrences in range, part 2 XORs two positions.
import sys
p1 = p2 = 0
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt"):
    rng, ch, pw = line.split()
    lo, hi = map(int, rng.split("-"))
    ch = ch[0]
    p1 += lo <= pw.count(ch) <= hi
    p2 += (pw[lo - 1] == ch) != (pw[hi - 1] == ch)
print(p1)
print(p2)
