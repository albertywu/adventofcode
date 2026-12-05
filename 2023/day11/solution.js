// Day 11: sum of pairwise Manhattan distances after expanding empty rows/cols.
// Expand each coordinate, then sum pair distances per axis via sorted prefix sums.
const fs = require("fs");
const lines = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean);
const gal = [];
lines.forEach((l, r) => [...l].forEach((ch, c) => { if (ch === "#") gal.push([r, c]); }));

function solve(factor) {
  const axis = (idx) => {
    const occ = new Set(gal.map((g) => g[idx]));
    const out = gal.map((g) => {
      let empty = 0;
      for (let k = 0; k < g[idx]; k++) if (!occ.has(k)) empty++;
      return g[idx] + empty * (factor - 1);
    });
    out.sort((a, b) => a - b);
    let total = 0, prefix = 0;
    out.forEach((x, i) => { total += x * i - prefix; prefix += x; });
    return total;
  };
  return axis(0) + axis(1);
}
console.log(solve(2));
console.log(solve(1000000));
