// Day 9: extrapolate with repeated differences; next value = sum of last elements, previous = same on reversed row.
const fs = require("fs");
function extrap(v) {
  if (v.every((x) => x === 0)) return 0;
  return v[v.length - 1] + extrap(v.slice(1).map((x, i) => x - v[i]));
}
const rows = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean).map((l) => l.split(" ").map(Number));
console.log(rows.reduce((s, r) => s + extrap(r), 0));
console.log(rows.reduce((s, r) => s + extrap([...r].reverse()), 0));
