# Day 4: matches per card; part 1 = 2^(m-1) points, part 2 = each card wins copies of the next m cards.
import sys
cards = []
for line in open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().splitlines():
    w, h = line.split(":")[1].split("|")
    cards.append(len(set(w.split()) & set(h.split())))
print(sum(2 ** (m - 1) for m in cards if m))
cnt = [1] * len(cards)
for i, m in enumerate(cards):
    for j in range(i + 1, min(len(cards), i + 1 + m)): cnt[j] += cnt[i]
print(sum(cnt))
