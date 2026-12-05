// Count '@' cells with <4 neighbouring '@' (p1); p2 repeatedly removes them until stable.
const fs = require("fs");
const g = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean).map((l) => l.split(""));
const H = g.length, W = g[0].length;
function removable() {
  const out = [];
  for (let y = 0; y < H; y++)
    for (let x = 0; x < W; x++) {
      if (g[y][x] !== "@") continue;
      let n = 0;
      for (let dy = -1; dy <= 1; dy++)
        for (let dx = -1; dx <= 1; dx++) {
          if (!dy && !dx) continue;
          const yy = y + dy, xx = x + dx;
          if (yy >= 0 && yy < H && xx >= 0 && xx < W && g[yy][xx] === "@") n++;
        }
      if (n < 4) out.push([y, x]);
    }
  return out;
}
let batch = removable();
console.log(batch.length);
let total = 0;
while (batch.length) {
  total += batch.length;
  for (const [y, x] of batch) g[y][x] = ".";
  batch = removable();
}
console.log(total);
