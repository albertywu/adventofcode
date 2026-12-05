# The four trap rules reduce to: new tile is a trap iff left != right. Count safe tiles over N rows.
import sys

def safe_tiles(first, rows):
    width = len(first)
    mask = (1 << width) - 1
    row = sum(1 << (width - 1 - i) for i, c in enumerate(first) if c == "^")  # bit set = trap
    safe = 0
    for _ in range(rows):
        safe += width - bin(row).count("1")
        row = ((row << 1) ^ (row >> 1)) & mask
    return safe

if __name__ == "__main__":
    first = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().strip()
    print(safe_tiles(first, 40))
    print(safe_tiles(first, 400000))
