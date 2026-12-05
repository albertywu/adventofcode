# Day 3: walk and record visited coordinates; part 2 alternates moves between Santa and Robo-Santa.
import sys
s = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()
D = {"^": (0, 1), "v": (0, -1), ">": (1, 0), "<": (-1, 0)}

def houses(n):
    pos = [(0, 0)] * n
    seen = {(0, 0)}
    for i, c in enumerate(s):
        k = i % n
        pos[k] = (pos[k][0] + D[c][0], pos[k][1] + D[c][1])
        seen.add(pos[k])
    return len(seen)

print(houses(1))
print(houses(2))
