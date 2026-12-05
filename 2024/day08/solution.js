// Day 8: for each ordered pair of same-frequency antennas, extend the line beyond the first (one step for part 1, all steps for part 2).
const g = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean);
const H = g.length, W = g[0].length;
const ant = {};
for (let r = 0; r < H; r++) for (let c = 0; c < W; c++) if (g[r][c] !== ".") (ant[g[r][c]] ||= []).push([r, c]);
const a1 = new Set(), a2 = new Set();
for (const pts of Object.values(ant)) for (const [r1, c1] of pts) for (const [r2, c2] of pts) {
  if (r1 === r2 && c1 === c2) continue;
  const dr = r1 - r2, dc = c1 - c2;
  let r = r1, c = c1, k = 0;
  while (r >= 0 && r < H && c >= 0 && c < W) {
    a2.add(r * W + c);
    if (k === 1) a1.add(r * W + c);
    r += dr; c += dc; k++;
  }
}
console.log(a1.size); console.log(a2.size);
