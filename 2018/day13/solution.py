# Simulate carts tick by tick in (row, col) order; crashed carts are removed immediately.
# Part 1: first crash position; part 2: position of the last surviving cart after its tick.
import sys

DIRS = {'^': (-1, 0), '>': (0, 1), 'v': (1, 0), '<': (0, -1)}
ORDER = '^>v<'  # clockwise


def main():
    grid = [list(l) for l in open(sys.argv[1] if len(sys.argv) > 1 else 'input.txt').read().split('\n') if l]
    carts = []  # [r, c, dir index, turn count]
    for r, row in enumerate(grid):
        for c, ch in enumerate(row):
            if ch in ORDER:
                carts.append([r, c, ORDER.index(ch), 0])
                row[c] = '-' if ch in '<>' else '|'
    first = None
    while True:
        carts.sort(key=lambda k: (k[0], k[1]))
        dead = set()
        for i, k in enumerate(carts):
            if i in dead:
                continue
            dr, dc = DIRS[ORDER[k[2]]]
            k[0] += dr
            k[1] += dc
            t = grid[k[0]][k[1]]
            if t == '/':
                k[2] = {0: 1, 1: 0, 2: 3, 3: 2}[k[2]]
            elif t == '\\':
                k[2] = {0: 3, 3: 0, 1: 2, 2: 1}[k[2]]
            elif t == '+':
                k[2] = (k[2] + (-1, 0, 1)[k[3] % 3]) % 4
                k[3] += 1
            for j, o in enumerate(carts):
                if j != i and j not in dead and o[0] == k[0] and o[1] == k[1]:
                    dead.update((i, j))
                    if first is None:
                        first = (k[1], k[0])
                    break
        carts = [k for i, k in enumerate(carts) if i not in dead]
        if len(carts) <= 1:
            break
    last = carts[0]
    print('%d,%d' % first)
    print('%d,%d' % (last[1], last[0]))


main()
