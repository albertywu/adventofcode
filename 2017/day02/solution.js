// Part 1: sum of (max-min) per row. Part 2: sum of a/b for the unique pair in each row where b divides a.
const fs = require("fs");
const rows = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")
  .filter((l) => l.trim()).map((l) => l.trim().split(/\s+/).map(Number));
let p1 = 0, p2 = 0;
for (const r of rows) {
  p1 += Math.max(...r) - Math.min(...r);
  for (const a of r) for (const b of r) if (a !== b && a % b === 0) p2 += a / b;
}
console.log(p1);
console.log(p2);
