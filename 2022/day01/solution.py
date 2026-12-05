# Sum calories per elf (blank-line separated groups); part 1 max, part 2 top-3 sum.
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
groups = open(path).read().strip().split("\n\n")
totals = sorted((sum(int(x) for x in g.split()) for g in groups), reverse=True)
print(totals[0])
print(sum(totals[:3]))
