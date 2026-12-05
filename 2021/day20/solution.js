// Enhance on a grid that grows by 1 each step; the infinite background is tracked (it flips if rule[0] is '#').
const fs = require("fs");
const [head, body] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
const rule = [...head.replace(/\n/g, "")].map((c) => (c === "#" ? 1 : 0));
let grid = body.split("\n").map((l) => [...l].map((c) => (c === "#" ? 1 : 0)));
let bg = 0;
for (let i = 1; i <= 50; i++) {
  const h = grid.length, w = grid[0].length;
  const at = (y, x) => (y >= 0 && y < h && x >= 0 && x < w ? grid[y][x] : bg);
  const out = [];
  for (let y = -1; y <= h; y++) {
    const row = [];
    for (let x = -1; x <= w; x++) {
      let idx = 0;
      for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) idx = idx * 2 + at(y + dy, x + dx);
      row.push(rule[idx]);
    }
    out.push(row);
  }
  grid = out;
  bg = rule[bg ? 511 : 0];
  if (i === 2 || i === 50) console.log(grid.reduce((s, r) => s + r.reduce((a, b) => a + b, 0), 0));
}
