// Day 15: part 1 merges per-sensor intervals on one row; part 2 intersects the diagonals just outside each sensor's
// diamond (the lone gap must lie on such a crossing) and tests candidates against every sensor.
const fs = require("fs");
const S = [];
for (const line of fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  if (!line.trim()) continue;
  const [sx, sy, bx, by] = line.match(/-?\d+/g).map(Number);
  S.push({ sx, sy, bx, by, r: Math.abs(sx - bx) + Math.abs(sy - by) });
}
const small = Math.max(...S.flatMap(s => [s.sx, s.sy, s.bx, s.by].map(Math.abs))) <= 100;
const [ROW, LIM] = small ? [10, 20] : [2000000, 4000000];

const iv = S.filter(s => s.r >= Math.abs(s.sy - ROW))
  .map(s => { const w = s.r - Math.abs(s.sy - ROW); return [s.sx - w, s.sx + w]; })
  .sort((a, b) => a[0] - b[0]);
let covered = 0, hi = null;
for (const [a, b] of iv) {
  if (hi === null || a > hi) { covered += b - a + 1; hi = b; }
  else if (b > hi) { covered += b - hi; hi = b; }
}
const beacons = new Set(S.filter(s => s.by === ROW).map(s => s.bx));
console.log(covered - beacons.size);

const asc = new Set(), desc = new Set();
for (const s of S) for (const d of [s.r + 1, -s.r - 1]) { asc.add(s.sy - s.sx + d); desc.add(s.sy + s.sx + d); }
let ans = null;
outer: for (const a of asc) for (const b of desc) {
  if ((a + b) % 2) continue;
  const x = (b - a) / 2, y = (a + b) / 2;
  if (x < 0 || x > LIM || y < 0 || y > LIM) continue;
  if (S.every(s => Math.abs(x - s.sx) + Math.abs(y - s.sy) > s.r)) { ans = x * 4000000 + y; break outer; }
}
console.log(ans);
