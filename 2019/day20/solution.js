// Day 20: BFS over the maze with portals as unit-cost edges. Part 2 adds a recursion level: inner portals go
// one level deeper, outer portals one level up (not allowed at level 0), and AA/ZZ only count at level 0.
const fs = require("fs");

const lines = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n");
while (lines.length && lines[lines.length - 1].trim() === "") lines.pop();
const H = lines.length, W = Math.max(...lines.map((l) => l.length));
const grid = lines.map((l) => l.padEnd(W));
const at = (x, y) => (x >= 0 && x < W && y >= 0 && y < H ? grid[y][x] : " ");
const isUpper = (c) => c >= "A" && c <= "Z";
const DIRS = [[1, 0], [-1, 0], [0, 1], [0, -1]];

const cells = new Map(); // label -> open cells
for (let y = 0; y < H; y++)
  for (let x = 0; x < W; x++) {
    if (grid[y][x] !== ".") continue;
    for (const [dx, dy] of DIRS) {
      const a = at(x + dx, y + dy), b = at(x + 2 * dx, y + 2 * dy);
      if (isUpper(a) && isUpper(b)) {
        const lab = dx + dy > 0 ? a + b : b + a;
        if (!cells.has(lab)) cells.set(lab, []);
        cells.get(lab).push([x, y]);
      }
    }
  }
const outer = (x, y) => x <= 2 || y <= 2 || x >= W - 3 || y >= H - 3;
const id = (x, y) => y * W + x;
const warp = new Map();
for (const c of cells.values())
  if (c.length === 2) { warp.set(id(...c[0]), c[1]); warp.set(id(...c[1]), c[0]); }
const start = cells.get("AA")[0], end = cells.get("ZZ")[0];

function bfs(recursive) {
  const maxLevel = cells.size + 1;
  const seen = new Set([id(...start) * 1000]);
  const q = [[start[0], start[1], 0, 0]];
  for (let h = 0; h < q.length; h++) {
    const [x, y, lv, d] = q[h];
    if (x === end[0] && y === end[1] && lv === 0) return d;
    const nxt = [];
    for (const [dx, dy] of DIRS) if (at(x + dx, y + dy) === ".") nxt.push([x + dx, y + dy, lv]);
    const w = warp.get(id(x, y));
    if (w) {
      const nl = recursive ? lv + (outer(x, y) ? -1 : 1) : lv;
      if (nl >= 0 && nl <= maxLevel) nxt.push([w[0], w[1], nl]);
    }
    for (const [nx, ny, nl] of nxt) {
      const k = id(nx, ny) * 1000 + nl;
      if (!seen.has(k)) { seen.add(k); q.push([nx, ny, nl, d + 1]); }
    }
  }
  return -1;
}

console.log(bfs(false));
console.log(bfs(true));
