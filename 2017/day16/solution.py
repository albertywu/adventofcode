# Run the dance once for part 1; for part 2 find the cycle length of the repeated dance and use 10^9 mod cycle.
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
n = int(sys.argv[2]) if len(sys.argv) > 2 else 16  # optional program count (the puzzle example uses 5)
moves = open(path).read().strip().split(",")
start = "abcdefghijklmnop"[:n]

def dance(s):
    p = list(s)
    for m in moves:
        if m[0] == "s":
            k = int(m[1:]) % n
            p = p[n - k:] + p[:n - k]
        elif m[0] == "x":
            a, b = map(int, m[1:].split("/"))
            p[a], p[b] = p[b], p[a]
        else:
            a, b = m[1:].split("/")
            i, j = p.index(a), p.index(b)
            p[i], p[j] = p[j], p[i]
    return "".join(p)

seen = [start]
s = start
while True:
    s = dance(s)
    if s == start:
        break
    seen.append(s)
print(dance(start))
print(seen[1000000000 % len(seen)])
