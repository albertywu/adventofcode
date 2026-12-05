// Brute-force the range: digits non-decreasing; part 1 needs a run >= 2, part 2 a run of exactly 2.
const fs = require("fs");
const [lo, hi] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("-").map(Number);
let p1 = 0, p2 = 0;
for (let n = lo; n <= hi; n++) {
  const s = String(n);
  let ok = true;
  for (let i = 1; i < s.length; i++) if (s[i] < s[i - 1]) ok = false;
  if (!ok) continue;
  const runs = (s.match(/(.)\1*/g) || []).map((r) => r.length);
  if (Math.max(...runs) >= 2) p1++;
  if (runs.includes(2)) p2++;
}
console.log(p1);
console.log(p2);
