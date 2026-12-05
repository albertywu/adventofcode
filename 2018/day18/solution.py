# Cellular automaton. Part 1: 10 steps. Part 2: 1e9 steps via cycle detection on grid states.
import sys


def step(g):
    h, w = len(g), len(g[0])
    out = []
    for r in range(h):
        row = []
        for c in range(w):
            t = y = 0
            for dr in (-1, 0, 1):
                for dc in (-1, 0, 1):
                    if (dr or dc) and 0 <= r + dr < h and 0 <= c + dc < w:
                        ch = g[r + dr][c + dc]
                        t += ch == '|'
                        y += ch == '#'
            ch = g[r][c]
            if ch == '.':
                ch = '|' if t >= 3 else '.'
            elif ch == '|':
                ch = '#' if y >= 3 else '|'
            else:
                ch = '#' if y >= 1 and t >= 1 else '.'
            row.append(ch)
        out.append(''.join(row))
    return out


def value(g):
    s = ''.join(g)
    return s.count('|') * s.count('#')


def main():
    g = [l for l in open(sys.argv[1] if len(sys.argv) > 1 else 'input.txt').read().split('\n') if l]
    seen = {}
    vals = []
    p1 = None
    i = 0
    while True:
        if i == 10:
            p1 = value(g)
        key = '\n'.join(g)
        if key in seen:
            start = seen[key]
            p2 = vals[start + (1000000000 - start) % (i - start)]
            break
        seen[key] = i
        vals.append(value(g))
        g = step(g)
        i += 1
    if p1 is None:  # cycle found before minute 10 (tiny inputs)
        p1 = vals[10] if 10 < len(vals) else vals[start + (10 - start) % (i - start)]
    print(p1)
    print(p2)


main()
