# Crab Cups as a successor array (linked list by label); part 2 uses 1M cups and 10M moves.
import sys
digits = [int(c) for c in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()]

def play(n, moves):
    order = digits + list(range(len(digits) + 1, n + 1))
    nxt = [0] * (n + 1)
    for a, b in zip(order, order[1:] + order[:1]):
        nxt[a] = b
    cur = order[0]
    for _ in range(moves):
        a = nxt[cur]; b = nxt[a]; c = nxt[b]
        nxt[cur] = nxt[c]
        d = cur - 1 or n
        while d in (a, b, c):
            d = d - 1 or n
        nxt[c] = nxt[d]
        nxt[d] = a
        cur = nxt[cur]
    return nxt

nxt = play(len(digits), 100)
s, x = "", nxt[1]
while x != 1:
    s += str(x)
    x = nxt[x]
print(s)
nxt = play(1000000, 10000000)
print(nxt[1] * nxt[nxt[1]])
