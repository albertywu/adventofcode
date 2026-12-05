// Day 1: sort both columns and pair them (part 1); weight left values by occurrences in right (part 2).
const fs = require("fs");
const rows = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean).map(l => l.trim().split(/\s+/).map(Number));
const a = rows.map(r => r[0]).sort((x, y) => x - y), b = rows.map(r => r[1]).sort((x, y) => x - y);
const c = new Map();
for (const y of b) c.set(y, (c.get(y) || 0) + 1);
let p1 = 0, p2 = 0;
a.forEach((x, i) => { p1 += Math.abs(x - b[i]); p2 += x * (c.get(x) || 0); });
console.log(p1); console.log(p2);
