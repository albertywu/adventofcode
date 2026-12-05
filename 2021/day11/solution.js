// Simulate steps: +1 everywhere, cascade flashes (each flash adds 1 to its 8 neighbours), reset flashed cells to 0.
// Part 1: flashes in the first 100 steps. Part 2: first step on which all cells flash.
const g = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean)
  .map((l) => [...l].map(Number));
const H = g.length, W = g[0].length;

function step() {
  const stack = [];
  for (let r = 0; r < H; r++)
    for (let c = 0; c < W; c++) if (++g[r][c] === 10) stack.push([r, c]);
  let flashed = 0;
  while (stack.length) {
    const [r, c] = stack.pop();
    flashed++;
    for (let dr = -1; dr <= 1; dr++)
      for (let dc = -1; dc <= 1; dc++) {
        const a = r + dr, b = c + dc;
        if ((dr || dc) && a >= 0 && a < H && b >= 0 && b < W && ++g[a][b] === 10) stack.push([a, b]);
      }
  }
  for (let r = 0; r < H; r++)
    for (let c = 0; c < W; c++) if (g[r][c] > 9) g[r][c] = 0;
  return flashed;
}

let total = 0, n = 0, firstAll = null;
while (firstAll === null || n < 100) {
  n++;
  const f = step();
  if (n <= 100) total += f;
  if (f === H * W && firstAll === null) firstAll = n;
}
console.log(total);
console.log(firstAll);
