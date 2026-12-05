// Day 6: simulate the guard (turn right at '#'). Part 2: try an obstacle on each visited cell, detect loops by repeated (pos, dir).
const g = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean);
const H = g.length, W = g[0].length;
let sr = 0, sc = 0;
const wall = new Uint8Array(H * W);
for (let r = 0; r < H; r++) for (let c = 0; c < W; c++) {
  if (g[r][c] === "#") wall[r * W + c] = 1;
  if (g[r][c] === "^") { sr = r; sc = c; }
}
const DR = [-1, 0, 1, 0], DC = [0, 1, 0, -1];
// returns visited cell list, or null on a loop
function walk(extra) {
  const seen = new Uint8Array(H * W * 4);
  const cells = [];
  let r = sr, c = sc, d = 0;
  for (;;) {
    const k = (r * W + c) * 4 + d;
    if (seen[k]) return null;
    if (!(seen[k - d] || seen[k - d + 1] || seen[k - d + 2] || seen[k - d + 3])) cells.push(r * W + c);
    seen[k] = 1;
    const nr = r + DR[d], nc = c + DC[d];
    if (nr < 0 || nr >= H || nc < 0 || nc >= W) return cells;
    if (wall[nr * W + nc] || nr * W + nc === extra) d = (d + 1) % 4;
    else { r = nr; c = nc; }
  }
}
const path = walk(-1);
console.log(path.length);
let p2 = 0;
for (const p of path) if (p !== sr * W + sc && walk(p) === null) p2++;
console.log(p2);
