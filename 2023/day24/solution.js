// Day 24: part 1 intersects 2D paths with exact BigInt cross products. Part 2: cross-product equations of 3 hailstones are linear in (p, v);
// solve the 6x6 system by Gaussian elimination modulo the prime 2**61-1 (the true solution is a small integer, so it is recovered exactly).
const fs = require("fs");
const stones = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n").map(line => {
  const [p, v] = line.split("@").map(s => s.split(",").map(x => BigInt(x.trim())));
  return [p, v];
});
const LO = 200000000000000n, HI = 400000000000000n;
let count = 0;
for (let i = 0; i < stones.length; i++) {
  const [[px, py], [vx, vy]] = stones[i];
  for (let j = i + 1; j < stones.length; j++) {
    const [[qx, qy], [wx, wy]] = stones[j];
    let den = vx * wy - vy * wx;
    if (den === 0n) continue;
    let tn = (qx - px) * wy - (qy - py) * wx;
    let sn = (qx - px) * vy - (qy - py) * vx;
    if (den < 0n) { den = -den; tn = -tn; sn = -sn; }
    if (tn < 0n || sn < 0n) continue;
    const x = px * den + tn * vx, y = py * den + tn * vy;
    if (LO * den <= x && x <= HI * den && LO * den <= y && y <= HI * den) count++;
  }
}
console.log(count);

const M = (1n << 61n) - 1n;
const mod = a => ((a % M) + M) % M;
const cross = (a, b) => [a[1]*b[2] - a[2]*b[1], a[2]*b[0] - a[0]*b[2], a[0]*b[1] - a[1]*b[0]];
const sub = (a, b) => a.map((x, i) => x - b[i]);
function powmod(b, e) { let r = 1n; b = mod(b); while (e > 0n) { if (e & 1n) r = r * b % M; b = b * b % M; e >>= 1n; } return r; }
const [p1, v1] = stones[0];
const A = [];
for (const [pa, va] of stones.slice(1, 3)) {
  const dv = sub(v1, va), dp = sub(p1, pa);
  const rhs = sub(cross(p1, v1), cross(pa, va));
  A.push([[0n, dv[2], -dv[1], 0n, -dp[2], dp[1]], rhs[0]]);
  A.push([[-dv[2], 0n, dv[0], dp[2], 0n, -dp[0]], rhs[1]]);
  A.push([[dv[1], -dv[0], 0n, -dp[1], dp[0], 0n], rhs[2]]);
}
const m = A.map(([r, b]) => [...r, b].map(mod));
for (let col = 0; col < 6; col++) {
  let piv = col;
  while (m[piv][col] === 0n) piv++;
  [m[col], m[piv]] = [m[piv], m[col]];
  const inv = powmod(m[col][col], M - 2n);
  m[col] = m[col].map(x => x * inv % M);
  for (let r = 0; r < 6; r++) {
    if (r !== col && m[r][col] !== 0n) {
      const f = m[r][col];
      m[r] = m[r].map((x, k) => mod(x - f * m[col][k]));
    }
  }
}
const sol = m.map(r => (r[6] < M / 2n ? r[6] : r[6] - M));
console.log(String(sol[0] + sol[1] + sol[2]));
