// Day 10: sorted adapters; part 1 = (#1-diffs)*(#3-diffs); part 2 = DP count of valid chains (steps of 1..3).
const fs = require("fs");
let a = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean).map(Number).sort((x, y) => x - y);
a = [0, ...a, a[a.length - 1] + 3];
let d1 = 0, d3 = 0;
for (let i = 1; i < a.length; i++) {
  if (a[i] - a[i - 1] === 1) d1++;
  if (a[i] - a[i - 1] === 3) d3++;
}
console.log(d1 * d3);
const ways = new Map([[0, 1n]]);
for (const x of a.slice(1)) ways.set(x, [1, 2, 3].reduce((s, k) => s + (ways.get(x - k) || 0n), 0n));
console.log(ways.get(a[a.length - 1]).toString());
