// Day 2: a report is safe if strictly monotone with steps of 1-3; part 2 tries removing each level.
const fs = require("fs");
const rows = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean).map(l => l.trim().split(/\s+/).map(Number));
function safe(r) {
  const d = r.slice(1).map((x, i) => x - r[i]);
  return d.every(x => x >= 1 && x <= 3) || d.every(x => x <= -1 && x >= -3);
}
console.log(rows.filter(safe).length);
console.log(rows.filter(r => r.some((_, i) => safe(r.filter((_, j) => j !== i)))).length);
