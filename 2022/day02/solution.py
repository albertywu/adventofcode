# Rock-paper-scissors as 0/1/2: outcome = (b-a+1)%3; part 2 reads the second column as the outcome instead.
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
p1 = p2 = 0
for line in open(path).read().split("\n"):
    if not line:
        continue
    a, b = ord(line[0]) - 65, ord(line[2]) - 88
    p1 += b + 1 + 3 * ((b - a + 1) % 3)
    p2 += (a + b - 1) % 3 + 1 + 3 * b
print(p1)
print(p2)
