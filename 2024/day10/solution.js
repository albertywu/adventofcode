// Day 10: DFS uphill from each 0; part 1 counts distinct reachable 9s, part 2 counts distinct trails (paths).
const g = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean).map(l => [...l.trim()].map(Number));
const H = g.length, W = g[0].length;
function walk(r, c, ends) {
  if (g[r][c] === 9) { ends.push(r * W + c); return; }
  for (const [dr, dc] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
    const y = r + dr, x = c + dc;
    if (y >= 0 && y < H && x >= 0 && x < W && g[y][x] === g[r][c] + 1) walk(y, x, ends);
  }
}
let p1 = 0, p2 = 0;
for (let r = 0; r < H; r++) for (let c = 0; c < W; c++) if (g[r][c] === 0) {
  const e = []; walk(r, c, e);
  p1 += new Set(e).size; p2 += e.length;
}
console.log(p1); console.log(p2);
