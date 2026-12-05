# Priority of the item common to both rucksack halves (p1) / to each group of three rucksacks (p2).
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
lines = [l for l in open(path).read().split("\n") if l]

def prio(c):
    return ord(c) - 96 if c.islower() else ord(c) - 38

p1 = 0
for l in lines:
    h = len(l) // 2
    p1 += prio((set(l[:h]) & set(l[h:])).pop())
p2 = 0
for i in range(0, len(lines), 3):
    p2 += prio(set.intersection(*map(set, lines[i:i + 3])).pop())
print(p1)
print(p2)
