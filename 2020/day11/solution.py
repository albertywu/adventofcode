# Day 11: cellular automaton on seats. Part 1 counts 8 neighbours (leave at 4); part 2 looks along each ray to the first seat (leave at 5).
import sys
grid = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
H, W = len(grid), len(grid[0])
DIRS = [(dy, dx) for dy in (-1, 0, 1) for dx in (-1, 0, 1) if dy or dx]

def neighbours(sight):
    nb = {}
    for y in range(H):
        for x in range(W):
            if grid[y][x] == ".":
                continue
            lst = []
            for dy, dx in DIRS:
                ny, nx = y + dy, x + dx
                while sight and 0 <= ny < H and 0 <= nx < W and grid[ny][nx] == ".":
                    ny, nx = ny + dy, nx + dx
                if 0 <= ny < H and 0 <= nx < W and grid[ny][nx] != ".":
                    lst.append((ny, nx))
            nb[(y, x)] = lst
    return nb

def settle(sight, limit):
    nb = neighbours(sight)
    occ = {p: False for p in nb}
    while True:
        new = {p: (not occ[p] and not any(occ[q] for q in nb[p])) or (occ[p] and sum(occ[q] for q in nb[p]) < limit)
               for p in nb}
        if new == occ:
            return sum(occ.values())
        occ = new

print(settle(False, 4))
print(settle(True, 5))
