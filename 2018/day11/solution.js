// Summed-area table over the 300x300 power grid; check every square size for the maximum total.
const fs = require("fs");
const serial = parseInt(fs.readFileSync(process.argv[2] || "input.txt", "utf8"), 10);
const N = 300, W = N + 1;
const sat = new Int32Array(W * W);
for (let y = 1; y <= N; y++) {
  for (let x = 1; x <= N; x++) {
    const rack = x + 10;
    const p = (Math.floor(((rack * y + serial) * rack) / 100) % 10) - 5;
    sat[y * W + x] = p + sat[(y - 1) * W + x] + sat[y * W + x - 1] - sat[(y - 1) * W + x - 1];
  }
}
function best(sizes) {
  let res = [-1e9, 0, 0, 0];
  for (const s of sizes) {
    for (let y = s; y <= N; y++) {
      for (let x = s; x <= N; x++) {
        const t = sat[y * W + x] - sat[(y - s) * W + x] - sat[y * W + x - s] + sat[(y - s) * W + x - s];
        if (t > res[0]) res = [t, x - s + 1, y - s + 1, s];
      }
    }
  }
  return res;
}
let r = best([3]);
console.log(`${r[1]},${r[2]}`);
const all = [];
for (let s = 1; s <= N; s++) all.push(s);
r = best(all);
console.log(`${r[1]},${r[2]},${r[3]}`);
