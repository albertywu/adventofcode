// Align scanners to scanner 0: for each of the 24 rotations, vote on translation offsets; >= 12 votes = match.
const fs = require("fs");

const PERMS = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];
const ROTS = [];
for (const perm of PERMS) {
  let parity = 0;
  for (let i = 0; i < 3; i++) for (let j = i + 1; j < 3; j++) if (perm[i] > perm[j]) parity++;
  for (let m = 0; m < 8; m++) {
    const signs = [0, 1, 2].map((b) => (m >> b & 1 ? -1 : 1));
    if ((parity + signs.filter((s) => s < 0).length) % 2 === 0) ROTS.push([perm, signs]);
  }
}
const rot = (p, [perm, signs]) => [0, 1, 2].map((i) => signs[i] * p[perm[i]]);

function align(known, beacons) {
  for (const r of ROTS) {
    const rotated = beacons.map((p) => rot(p, r));
    const votes = new Map();
    for (const k of known)
      for (const p of rotated) {
        const key = `${k[0] - p[0]},${k[1] - p[1]},${k[2] - p[2]}`;
        const n = (votes.get(key) || 0) + 1;
        votes.set(key, n);
        if (n >= 12) {
          const off = key.split(",").map(Number);
          return [off, rotated.map((q) => [q[0] + off[0], q[1] + off[1], q[2] + off[2]])];
        }
      }
  }
  return null;
}

const scanners = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n")
  .map((b) => b.split("\n").slice(1).map((l) => l.split(",").map(Number)));
const placed = new Map([[0, [0, 0, 0]]]);
const beacons = new Set(scanners[0].map((p) => p.join(",")));
const pending = [0];
while (pending.length) {
  const ref = scanners[pending.pop()];
  for (let i = 0; i < scanners.length; i++) {
    if (placed.has(i)) continue;
    const res = align(ref, scanners[i]);
    if (res) {
      placed.set(i, res[0]);
      scanners[i] = res[1];
      for (const p of res[1]) beacons.add(p.join(","));
      pending.push(i);
    }
  }
}
console.log(beacons.size);
const pos = [...placed.values()];
let best = 0;
for (const p of pos) for (const q of pos) best = Math.max(best, Math.abs(p[0] - q[0]) + Math.abs(p[1] - q[1]) + Math.abs(p[2] - q[2]));
console.log(best);
