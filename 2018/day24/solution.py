# Simulate the fight (target selection by power/initiative, attacks by initiative).
# Part 2: binary search is unsafe (non-monotonic), so scan boosts upward; stalemates count as losses.
import sys, re

def parse(path):
    groups = []
    side = None
    for line in open(path):
        line = line.strip()
        if line.startswith("Immune"): side = 0
        elif line.startswith("Infection"): side = 1
        elif line:
            m = re.match(r"(\d+) units each with (\d+) hit points (?:\((.*?)\) )?with an attack that does (\d+) (\w+) damage at initiative (\d+)", line)
            n, hp, mods, dmg, typ, ini = m.groups()
            weak, imm = set(), set()
            for part in (mods or "").split("; "):
                if part.startswith("weak to "): weak = set(part[8:].split(", "))
                elif part.startswith("immune to "): imm = set(part[10:].split(", "))
            groups.append([side, int(n), int(hp), weak, imm, int(dmg), typ, int(ini)])
    return groups

def damage(a, d):
    if a[6] in d[4]: return 0
    p = a[1] * a[5]
    return p * 2 if a[6] in d[3] else p

def fight(groups, boost):
    gs = [list(g) for g in groups]
    for g in gs:
        if g[0] == 0: g[5] += boost
    while True:
        gs = [g for g in gs if g[1] > 0]
        if len({g[0] for g in gs}) < 2: break
        taken = set()
        targets = {}
        for a in sorted(gs, key=lambda g: (-g[1] * g[5], -g[7])):
            best = None
            for i, d in enumerate(gs):
                if d[0] == a[0] or i in taken: continue
                dm = damage(a, d)
                if dm == 0: continue
                key = (dm, d[1] * d[5], d[7])
                if best is None or key > best[0]: best = (key, i)
            if best:
                taken.add(best[1])
                targets[id(a)] = gs[best[1]]
        killed = 0
        for a in sorted(gs, key=lambda g: -g[7]):
            if a[1] <= 0 or id(a) not in targets: continue
            d = targets[id(a)]
            k = min(d[1], damage(a, d) // d[2])
            d[1] -= k
            killed += k
        if killed == 0: return None, 0
    return gs[0][0], sum(g[1] for g in gs)

def main():
    groups = parse(sys.argv[1] if len(sys.argv) > 1 else "input.txt")
    print(fight(groups, 0)[1])
    boost = 1
    while True:
        w, u = fight(groups, boost)
        if w == 0:
            print(u)
            break
        boost += 1

main()
