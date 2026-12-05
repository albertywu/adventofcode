# Dijkstra over game states keyed by mana spent; part 2 adds 1 hp loss per player turn.
import sys, re, heapq
bhp, bdmg = map(int, re.findall(r"\d+", open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read()))
SPELLS = [(53, 0), (73, 0), (113, 6), (173, 6), (229, 5)]  # cost, effect duration

def effects(bh, mana, sh, po, re_):
    armor = 0
    if sh: armor = 7; sh -= 1
    if po: bh -= 3; po -= 1
    if re_: mana += 101; re_ -= 1
    return bh, mana, sh, po, re_, armor

def solve(hard):
    pq = [(0, 50, 500, bhp, 0, 0, 0)]
    seen = set()
    while pq:
        spent, hp, mana, bh, sh, po, rc = heapq.heappop(pq)
        if bh <= 0: return spent
        if (hp, mana, bh, sh, po, rc) in seen: continue
        seen.add((hp, mana, bh, sh, po, rc))
        if hard:
            hp -= 1
            if hp <= 0: continue
        bh, mana, sh, po, rc, _ = effects(bh, mana, sh, po, rc)
        if bh <= 0:
            heapq.heappush(pq, (spent, hp, mana, bh, sh, po, rc)); continue
        for i, (cost, dur) in enumerate(SPELLS):
            if cost > mana: continue
            if (i == 2 and sh) or (i == 3 and po) or (i == 4 and rc): continue
            h2, m2, b2, s2, p2, r2 = hp, mana - cost, bh, sh, po, rc
            if i == 0: b2 -= 4
            elif i == 1: b2 -= 2; h2 += 2
            elif i == 2: s2 = dur
            elif i == 3: p2 = dur
            else: r2 = dur
            if b2 > 0:
                b2, m2, s2, p2, r2, armor = effects(b2, m2, s2, p2, r2)
                if b2 > 0:
                    h2 -= max(1, bdmg - armor)
                    if h2 <= 0: continue
            heapq.heappush(pq, (spent + cost, h2, m2, b2, s2, p2, r2))
    return -1

print(solve(False))
print(solve(True))
