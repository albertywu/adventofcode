// Day 21: BFS distances on the infinitely tiled map. Part 2: reachable count is quadratic in k for steps = r + k*size, so fit through k=0,1,2.
const fs = require("fs");
const grid = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n");
const n = grid.length;
let sr = 0, sc = 0;
grid.forEach((row, r) => { if (row.includes("S")) { sr = r; sc = row.indexOf("S"); } });
const mod = (a) => ((a % n) + n) % n;

function distances(limit) {
  const dist = new Map([[sr + "," + sc, 0]]);
  let frontier = [[sr, sc]];
  for (let d = 1; d <= limit; d++) {
    const nxt = [];
    for (const [r, c] of frontier) {
      for (const [nr, nc] of [[r + 1, c], [r - 1, c], [r, c + 1], [r, c - 1]]) {
        const key = nr + "," + nc;
        if (!dist.has(key) && grid[mod(nr)][mod(nc)] !== "#") { dist.set(key, d); nxt.push([nr, nc]); }
      }
    }
    frontier = nxt;
  }
  return [...dist.values()];
}
const STEPS = 26501365;
const r = STEPS % n, k = Math.floor(STEPS / n);
const dists = distances(r + 2 * n);
const reach = (steps) => dists.filter(d => d <= steps && d % 2 === steps % 2).length;
console.log(reach(64));
const [a0, a1, a2] = [0, 1, 2].map(i => BigInt(reach(r + i * n)));
const K = BigInt(k);
console.log(String(a0 + K * (a1 - a0) + (K * (K - 1n)) / 2n * (a2 - 2n * a1 + a0)));
