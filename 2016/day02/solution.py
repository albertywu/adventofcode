# Simulate moves on two keypad layouts; a move onto a blank cell is ignored.
import sys
lines = open(sys.argv[1] if len(sys.argv) > 1 else "input.txt").read().split()
PAD1 = ["123", "456", "789"]
PAD2 = ["  1  ", " 234 ", "56789", " ABC ", "  D  "]
D = {"U": (-1, 0), "D": (1, 0), "L": (0, -1), "R": (0, 1)}

def code(pad):
    r, c = next((i, row.index("5")) for i, row in enumerate(pad) if "5" in row)
    out = ""
    for ln in lines:
        for ch in ln:
            nr, nc = r + D[ch][0], c + D[ch][1]
            if 0 <= nr < len(pad) and 0 <= nc < len(pad[nr]) and pad[nr][nc] != " ":
                r, c = nr, nc
        out += pad[r][c]
    return out

print(code(PAD1))
print(code(PAD2))
