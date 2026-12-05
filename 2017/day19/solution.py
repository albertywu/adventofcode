# Walk the path: go straight, at '+' turn to the perpendicular side that has track; collect letters and count steps.
import sys
path = sys.argv[1] if len(sys.argv) > 1 else "input.txt"
grid = open(path).read().split("\n")
while grid and not grid[-1].strip():
    grid.pop()

def at(r, c):
    return grid[r][c] if 0 <= r < len(grid) and 0 <= c < len(grid[r]) else " "

r, c = 0, grid[0].index("|")
dr, dc = 1, 0
letters, steps = "", 0
while at(r, c) != " ":
    ch = at(r, c)
    if ch.isalpha():
        letters += ch
    elif ch == "+":
        for ndr, ndc in ((dc, dr), (-dc, -dr)):
            if at(r + ndr, c + ndc) != " ":
                dr, dc = ndr, ndc
                break
    steps += 1
    r, c = r + dr, c + dc
print(letters)
print(steps)
