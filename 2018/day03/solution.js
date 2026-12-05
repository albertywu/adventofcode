// Paint every claim onto a 1000x1000 grid counting coverage; part 2 is the claim whose cells are all covered once.
const fs = require("fs");
const claims = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean)
  .map((l) => l.match(/\d+/g).map(Number));
const N = 1000;
const grid = new Int32Array(N * N);
for (const [, x, y, w, h] of claims)
  for (let i = y; i < y + h; i++) for (let j = x; j < x + w; j++) grid[i * N + j]++;
let over = 0;
for (const c of grid) if (c > 1) over++;
console.log(over);
for (const [id, x, y, w, h] of claims) {
  let ok = true;
  for (let i = y; i < y + h && ok; i++) for (let j = x; j < x + w; j++) if (grid[i * N + j] !== 1) { ok = false; break; }
  if (ok) { console.log(id); break; }
}
