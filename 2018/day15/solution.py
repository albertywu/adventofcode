# Direct simulation of the combat. Movement uses a BFS from the unit to find the nearest
# in-range square (ties by reading order), then BFS from that target to pick the first step.
# Part 2: raise elf attack power until the elves win without losing anyone.
import sys

DIRS = ((-1, 0), (0, -1), (0, 1), (1, 0))  # reading order


def bfs(grid, occupied, src):
    dist = {src: 0}
    q = [src]
    for p in q:
        for dr, dc in DIRS:
            n = (p[0] + dr, p[1] + dc)
            if n not in dist and grid[n[0]][n[1]] != '#' and n not in occupied:
                dist[n] = dist[p] + 1
                q.append(n)
    return dist


def fight(lines, elf_power, abort_on_elf_death):
    grid = [row.replace('G', '.').replace('E', '.') for row in lines]
    units = []  # [r, c, type, hp]
    for r, row in enumerate(lines):
        for c, ch in enumerate(row):
            if ch in 'GE':
                units.append([r, c, ch, 200])
    rounds = 0
    while True:
        units.sort(key=lambda u: (u[0], u[1]))
        for u in units:
            if u[3] <= 0:
                continue
            enemies = [e for e in units if e[3] > 0 and e[2] != u[2]]
            if not enemies:
                return rounds * sum(x[3] for x in units if x[3] > 0), u[2]
            occupied = {(x[0], x[1]) for x in units if x[3] > 0 and x is not u}
            targets = {(e[0] + dr, e[1] + dc) for e in enemies for dr, dc in DIRS}
            if (u[0], u[1]) not in targets:
                dist = bfs(grid, occupied, (u[0], u[1]))
                reach = [(d, p) for p, d in dist.items() if p in targets]
                if reach:
                    goal = min(reach)[1]
                    back = bfs(grid, occupied, goal)
                    step = min((back[(u[0] + dr, u[1] + dc)], (u[0] + dr, u[1] + dc))
                               for dr, dc in DIRS if (u[0] + dr, u[1] + dc) in back)[1]
                    u[0], u[1] = step
            adj = [e for e in enemies if abs(e[0] - u[0]) + abs(e[1] - u[1]) == 1]
            if adj:
                t = min(adj, key=lambda e: (e[3], e[0], e[1]))
                t[3] -= elf_power if u[2] == 'E' else 3
                if t[3] <= 0 and t[2] == 'E' and abort_on_elf_death:
                    return None, 'G'
        units = [u for u in units if u[3] > 0]
        rounds += 1


def main():
    lines = [l for l in open(sys.argv[1] if len(sys.argv) > 1 else 'input.txt').read().split('\n') if l]
    print(fight(lines, 3, False)[0])
    power = 4
    while True:
        out, winner = fight(lines, power, True)
        if out is not None:
            print(out)
            return
        power += 1


main()
