with open('6.in') as f:
    grid = [list(line.rstrip('\n')) for line in f if line.strip()]

rows, cols = len(grid), len(grid[0])
dirs = [(-1, 0), (0, 1), (1, 0), (0, -1)]  # up, right, down, left
dir_i = 0
r = c = None
for i in range(rows):
    for j in range(cols):
        if grid[i][j] == '^':
            r, c = i, j
            grid[i][j] = '.'
            break
    if r is not None:
        break

visited = set()
while 0 <= r < rows and 0 <= c < cols:
    visited.add((r, c))
    dr, dc = dirs[dir_i]
    nr, nc = r + dr, c + dc
    if 0 <= nr < rows and 0 <= nc < cols and grid[nr][nc] == '#':
        dir_i = (dir_i + 1) % 4
    else:
        r, c = nr, nc

print(len(visited))
