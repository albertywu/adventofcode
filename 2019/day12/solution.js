// N-body: simulate 1000 steps for energy; axes are independent, so part 2 = LCM of per-axis cycle lengths.
const fs = require("fs");
const text = fs.readFileSync(process.argv[2] || "input.txt", "utf8");
const rows = text.split("\n").filter((l) => l.trim()).map((l) => (l.match(/-?\d+/g) || []).map(Number));
const axes = [0, 1, 2].map((a) => rows.map((r) => r[a]));

function step(p, v) {
  const n = p.length;
  for (let i = 0; i < n; i++)
    for (let j = 0; j < n; j++) v[i] += Math.sign(p[j] - p[i]);
  for (let i = 0; i < n; i++) p[i] += v[i];
}

function energy(steps) {
  const ps = axes.map((a) => a.slice());
  const vs = axes.map((a) => a.map(() => 0));
  for (let s = 0; s < steps; s++) for (let a = 0; a < 3; a++) step(ps[a], vs[a]);
  let total = 0;
  for (let i = 0; i < ps[0].length; i++) {
    let pot = 0, kin = 0;
    for (let a = 0; a < 3; a++) { pot += Math.abs(ps[a][i]); kin += Math.abs(vs[a][i]); }
    total += pot * kin;
  }
  return total;
}

function period(a) {
  const p = a.slice(), v = a.map(() => 0);
  for (let n = 1; ; n++) {
    step(p, v);
    if (p.every((x, i) => x === a[i]) && v.every((x) => x === 0)) return n;
  }
}

const gcd = (a, b) => (b === 0n ? a : gcd(b, a % b));
console.log(energy(1000));
let l = 1n;
for (const a of axes) {
  const t = BigInt(period(a));
  l = (l * t) / gcd(l, t);
}
console.log(l.toString());
