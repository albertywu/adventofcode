// Part 1: low points are cells lower than all 4 neighbours (risk = height+1). Part 2: flood-fill basins (regions
// separated by 9s) and multiply the three largest sizes.
const g = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean)
  .map((l) => [...l].map(Number));
const H = g.length, W = g[0].length;
const DIRS = [[1, 0], [-1, 0], [0, 1], [0, -1]];
const nbrs = (r, c) => DIRS.map(([dr, dc]) => [r + dr, c + dc]).filter(([a, b]) => a >= 0 && a < H && b >= 0 && b < W);

let p1 = 0;
for (let r = 0; r < H; r++)
  for (let c = 0; c < W; c++)
    if (nbrs(r, c).every(([a, b]) => g[r][c] < g[a][b])) p1 += g[r][c] + 1;
console.log(p1);

const seen = g.map((row) => row.map(() => false));
const sizes = [];
for (let r = 0; r < H; r++)
  for (let c = 0; c < W; c++) {
    if (g[r][c] === 9 || seen[r][c]) continue;
    seen[r][c] = true;
    const stack = [[r, c]];
    let n = 0;
    while (stack.length) {
      const [cr, cc] = stack.pop();
      n++;
      for (const [a, b] of nbrs(cr, cc))
        if (g[a][b] !== 9 && !seen[a][b]) { seen[a][b] = true; stack.push([a, b]); }
    }
    sizes.push(n);
  }
sizes.sort((x, y) => y - x);
console.log(sizes[0] * sizes[1] * sizes[2]);
