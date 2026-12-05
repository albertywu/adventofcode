// Day 13: mirror lines. Count mismatching cells across each candidate line; part 1 wants 0, part 2 exactly 1.
const fs = require("fs");
function summarize(g, want) {
  const h = g.length, w = g[0].length;
  for (let r = 1; r < h; r++) {
    let bad = 0;
    for (let k = 0; k < Math.min(r, h - r); k++) for (let c = 0; c < w; c++) if (g[r-1-k][c] !== g[r+k][c]) bad++;
    if (bad === want) return 100 * r;
  }
  for (let c = 1; c < w; c++) {
    let bad = 0;
    for (let k = 0; k < Math.min(c, w - c); k++) for (let y = 0; y < h; y++) if (g[y][c-1-k] !== g[y][c+k]) bad++;
    if (bad === want) return c;
  }
  return 0;
}
const blocks = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n").map(b => b.split("\n"));
console.log(blocks.reduce((s, b) => s + summarize(b, 0), 0));
console.log(blocks.reduce((s, b) => s + summarize(b, 1), 0));
