// Day 13: compare nested packets recursively; part 2 sorts all packets with the same comparator.
const fs = require("fs");
const cmp = (a, b) => {
  if (typeof a === "number" && typeof b === "number") return Math.sign(a - b);
  if (typeof a === "number") a = [a];
  if (typeof b === "number") b = [b];
  for (let i = 0; i < Math.min(a.length, b.length); i++) {
    const c = cmp(a[i], b[i]);
    if (c) return c;
  }
  return Math.sign(a.length - b.length);
};
const pk = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(l => l.trim()).map(l => JSON.parse(l));
let p1 = 0;
for (let i = 0; i < pk.length / 2; i++) if (cmp(pk[2 * i], pk[2 * i + 1]) < 0) p1 += i + 1;
const d1 = [[2]], d2 = [[6]];
pk.push(d1, d2);
pk.sort(cmp);
console.log(p1);
console.log((pk.indexOf(d1) + 1) * (pk.indexOf(d2) + 1));
