// Day 6: per blank-line group, part 1 sums size of union of answers, part 2 size of intersection.
const fs = require("fs");
const groups = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
let p1 = 0, p2 = 0;
for (const g of groups) {
  const people = g.split("\n").map((p) => new Set(p));
  const all = new Set(people.flatMap((s) => [...s]));
  p1 += all.size;
  p2 += [...all].filter((c) => people.every((s) => s.has(c))).length;
}
console.log(p1);
console.log(p2);
