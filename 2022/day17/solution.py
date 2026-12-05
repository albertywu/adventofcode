# Day 17: simulate Tetris-like rocks with row bitmasks; for 10^12 rocks detect a repeat of
# (rock kind, jet index, top 40 rows) and extrapolate the height gained per cycle.
import sys

jets = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()
SHAPES = [
    [0b0011110],
    [0b0001000, 0b0011100, 0b0001000],
    [0b0011100, 0b0000100, 0b0000100],
    [0b0010000] * 4,
    [0b0011000] * 2,
]

def height_after(n):
    rows = []  # rows[0] is the floor level, bit 6 = leftmost column
    j = 0
    seen = {}
    extra = 0
    i = 0
    while i < n:
        shape = list(SHAPES[i % 5])
        y = len(rows) + 3
        def hit(sh, yy):
            return any(yy + k < len(rows) and rows[yy + k] & r for k, r in enumerate(sh))
        while True:
            push = jets[j]; j = (j + 1) % len(jets)
            if push == "<":
                moved = [r << 1 for r in shape]
                if not any(r & 0b1000000 for r in shape) and not hit(moved, y): shape = moved
            else:
                moved = [r >> 1 for r in shape]
                if not any(r & 1 for r in shape) and not hit(moved, y): shape = moved
            if y > 0 and not hit(shape, y - 1): y -= 1
            else: break
        for k, r in enumerate(shape):
            if y + k < len(rows): rows[y + k] |= r
            else: rows.append(r)
        i += 1
        key = (i % 5, j, tuple(rows[-40:]))
        if key in seen and not extra:
            pi, ph = seen[key]
            cycles = (n - i) // (i - pi)
            extra = cycles * (len(rows) - ph)
            i += cycles * (i - pi)
        else:
            seen[key] = (i, len(rows))
    return len(rows) + extra

print(height_after(2022))
print(height_after(1000000000000))
