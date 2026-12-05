# Part 1: sum of (max-min) per row. Part 2: sum of a/b for the unique pair in each row where b divides a.
import sys
rows = [list(map(int, l.split())) for l in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt") if l.strip()]
print(sum(max(r) - min(r) for r in rows))
print(sum(a // b for r in rows for a in r for b in r if a != b and a % b == 0))
