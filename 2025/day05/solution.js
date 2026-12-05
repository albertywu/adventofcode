// Parse ranges + IDs; p1 counts IDs inside any range; p2 sums the size of the merged range union.
const fs = require("fs");
const [top, bottom] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
const ranges = top.split("\n").map((l) => l.split("-").map(BigInt)).sort((x, y) => (x[0] < y[0] ? -1 : x[0] > y[0] ? 1 : 0));
const ids = bottom.split(/\s+/).map(BigInt);
console.log(String(ids.filter((i) => ranges.some(([a, b]) => a <= i && i <= b)).length));
let total = 0n, hi = -1n;
for (let [a, b] of ranges) {
  if (a < hi + 1n) a = hi + 1n;
  if (b >= a) { total += b - a + 1n; hi = b; }
}
console.log(String(total));
