// Simulate enough ticks for the swarm to settle; part 1 = closest particle at the end, part 2 = survivors after collisions.
const fs = require("fs");
const path = process.argv[2] || "input.txt";
const ps = fs.readFileSync(path, "utf8").split("\n").filter((l) => l.trim())
  .map((l) => l.match(/-?\d+/g).map(Number));
const TICKS = 1000;
function step(p) {
  p[3] += p[6]; p[4] += p[7]; p[5] += p[8];
  p[0] += p[3]; p[1] += p[4]; p[2] += p[5];
}
const dist = (p) => Math.abs(p[0]) + Math.abs(p[1]) + Math.abs(p[2]);
let a = ps.map((p) => p.slice());
for (let t = 0; t < TICKS; t++) a.forEach(step);
let best = 0;
for (let i = 1; i < a.length; i++) if (dist(a[i]) < dist(a[best])) best = i;
console.log(best);
let b = ps.map((p) => p.slice());
for (let t = 0; t < TICKS; t++) {
  const seen = new Map();
  for (const p of b) { const k = p[0] + "," + p[1] + "," + p[2]; seen.set(k, (seen.get(k) || 0) + 1); }
  b = b.filter((p) => seen.get(p[0] + "," + p[1] + "," + p[2]) === 1);
  b.forEach(step);
}
console.log(b.length);
