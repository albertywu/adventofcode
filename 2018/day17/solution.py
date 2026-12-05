# Iterative water flow: a stack of falling streams; each stream falls until it lands, then
# spreads sideways, rising a row at a time while bounded by walls on both sides (settled ~).
# An unbounded row becomes flowing water (|) and spawns new streams at its open edges.
import re
import sys


def main():
    veins = [tuple(map(int, re.findall(r'\d+', l))) + (l[0],) for l in
             open(sys.argv[1] if len(sys.argv) > 1 else 'input.txt').read().split('\n') if l]
    cells = []  # (x, y)
    for a, b0, b1, kind in veins:
        for b in range(b0, b1 + 1):
            cells.append((a, b) if kind == 'x' else (b, a))
    min_y = min(y for x, y in cells)
    max_y = max(y for x, y in cells)
    min_x = min(x for x, y in cells) - 2
    max_x = max(x for x, y in cells) + 2
    w = max_x - min_x + 1
    g = [['.'] * w for _ in range(max_y + 2)]
    for x, y in cells:
        g[y][x - min_x] = '#'
    stack = [(500 - min_x, 0)]
    while stack:
        x, y = stack.pop()
        while y < max_y and g[y + 1][x] == '.':
            y += 1
            g[y][x] = '|'
        if y >= max_y or g[y + 1][x] == '|':
            continue
        while True:
            lo = x
            while g[y + 1][lo] in '#~' and g[y][lo - 1] != '#':
                lo -= 1
            hi = x
            while g[y + 1][hi] in '#~' and g[y][hi + 1] != '#':
                hi += 1
            left_wall = g[y][lo - 1] == '#' and g[y + 1][lo] in '#~'
            right_wall = g[y][hi + 1] == '#' and g[y + 1][hi] in '#~'
            if left_wall and right_wall:
                for i in range(lo, hi + 1):
                    g[y][i] = '~'
                y -= 1
                g[y][x] = '|'
                continue
            for i in range(lo, hi + 1):
                g[y][i] = '|'
            if not left_wall and g[y + 1][lo] == '.':
                stack.append((lo, y))
            if not right_wall and g[y + 1][hi] == '.':
                stack.append((hi, y))
            break
    rows = g[min_y:max_y + 1]
    print(sum(r.count('~') + r.count('|') for r in rows))
    print(sum(r.count('~') for r in rows))


main()
