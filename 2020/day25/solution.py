# Discrete log of the card key by repeated multiplication (subject 7, mod 20201227), then transform the door key. Part 2 is the free star.
import sys
card, door = map(int, open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split())
M = 20201227
v, loops = 1, 0
while v != card:
    v = v * 7 % M
    loops += 1
print(pow(door, loops, M))
print("*")
