with open('6.in') as f:
    grid = [list(line.rstrip('\n')) for line in f if line.strip()]

rows, cols = len(grid), len(grid[0])
dirs = [(-1, 0), (0, 1), (1, 0), (0, -1)]  # up, right, down, left
start_r = start_c = None
for i in range(rows):
    for j in range(cols):
        if grid[i][j] == '^':
            start_r, start_c = i, j
            grid[i][j] = '.'
            break
    if start_r is not None:
        break


def causes_loop(obstacle):
    orow, ocol = obstacle
    r, c, dir_i = start_r, start_c, 0
    seen = set()
    while 0 <= r < rows and 0 <= c < cols:
        state = (r, c, dir_i)
        if state in seen:
            return True
        seen.add(state)
        dr, dc = dirs[dir_i]
        nr, nc = r + dr, c + dc
        if 0 <= nr < rows and 0 <= nc < cols and (grid[nr][nc] == '#' or (nr, nc) == (orow, ocol)):
            dir_i = (dir_i + 1) % 4
        else:
            r, c = nr, nc
    return False


# Only positions on the original path can affect the patrol (skip start).
r, c, dir_i = start_r, start_c, 0
path = set()
while 0 <= r < rows and 0 <= c < cols:
    path.add((r, c))
    dr, dc = dirs[dir_i]
    nr, nc = r + dr, c + dc
    if 0 <= nr < rows and 0 <= nc < cols and grid[nr][nc] == '#':
        dir_i = (dir_i + 1) % 4
    else:
        r, c = nr, nc

path.discard((start_r, start_c))
count = sum(1 for pos in path if causes_loop(pos))
print(count)
