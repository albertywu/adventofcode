// Game of life on the grid for 100 steps; part 2 forces the four corners to stay on.
const fs = require("fs");
const grid0 = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(l => l.trim());
const H = grid0.length, W = grid0[0].length;
function run(stuck) {
  let g = grid0.map(r => [...r].map(c => c === "#"));
  const pin = () => { if (stuck) for (const y of [0, H - 1]) for (const x of [0, W - 1]) g[y][x] = true; };
  pin();
  for (let s = 0; s < 100; s++) {
    const n = g.map(r => r.map(() => false));
    for (let y = 0; y < H; y++)
      for (let x = 0; x < W; x++) {
        let c = 0;
        for (let j = Math.max(0, y - 1); j < Math.min(H, y + 2); j++)
          for (let i = Math.max(0, x - 1); i < Math.min(W, x + 2); i++) if (g[j][i]) c++;
        if (g[y][x]) c--;
        n[y][x] = c === 3 || (g[y][x] && c === 2);
      }
    g = n;
    pin();
  }
  return g.reduce((a, r) => a + r.filter(Boolean).length, 0);
}
console.log(run(false));
console.log(run(true));
