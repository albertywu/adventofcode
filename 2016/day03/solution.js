// Count valid triangles (two shorter sides sum > longest): by rows, then by vertical triples of columns.
const rows = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")
  .filter((l) => l.trim()).map((l) => l.trim().split(/\s+/).map(Number));
const ok = (t) => { const [a, b, c] = [...t].sort((x, y) => x - y); return a + b > c; };
let p1 = 0, p2 = 0;
for (const r of rows) if (ok(r)) p1++;
for (let i = 0; i + 2 < rows.length; i += 3)
  for (let c = 0; c < 3; c++) if (ok([rows[i][c], rows[i + 1][c], rows[i + 2][c]])) p2++;
console.log(p1);
console.log(p2);
