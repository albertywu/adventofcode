// Day 4: count XMAS in 8 directions; part 2 counts X-shaped MAS (both diagonals are MAS/SAM around an A).
const g = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean);
const H = g.length, W = g[0].length;
let p1 = 0, p2 = 0;
const ms = (a, b) => (a === "M" && b === "S") || (a === "S" && b === "M");
for (let r = 0; r < H; r++) for (let c = 0; c < W; c++) {
  for (let dr = -1; dr <= 1; dr++) for (let dc = -1; dc <= 1; dc++) {
    if (!dr && !dc) continue;
    let ok = true;
    for (let k = 0; k < 4 && ok; k++) {
      const y = r + dr * k, x = c + dc * k;
      ok = y >= 0 && y < H && x >= 0 && x < W && g[y][x] === "XMAS"[k];
    }
    if (ok) p1++;
  }
  if (g[r][c] === "A" && r > 0 && r < H - 1 && c > 0 && c < W - 1 &&
      ms(g[r - 1][c - 1], g[r + 1][c + 1]) && ms(g[r - 1][c + 1], g[r + 1][c - 1])) p2++;
}
console.log(p1); console.log(p2);
