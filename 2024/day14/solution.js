// Part 1: advance 100 s with modular wrap and multiply quadrant counts.
// Part 2: the tree appears at the first second when every robot stands on its own tile.
const fs = require("fs");
const robots = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")
  .filter(l => l.trim()).map(l => l.match(/-?\d+/g).map(Number));
const [W, H] = robots.length === 12 ? [11, 7] : [101, 103];
const mod = (a, m) => ((a % m) + m) % m;

const q = [0, 0, 0, 0];
for (const [x, y, vx, vy] of robots) {
  const px = mod(x + vx * 100, W), py = mod(y + vy * 100, H);
  if (px !== (W >> 1) && py !== (H >> 1)) q[(px > (W >> 1)) * 2 + (py > (H >> 1))]++;
}
console.log(q[0] * q[1] * q[2] * q[3]);

let ans = -1;
for (let t = 1; t <= W * H; t++) {
  const seen = new Set();
  for (const [x, y, vx, vy] of robots) seen.add(mod(x + vx * t, W) * H + mod(y + vy * t, H));
  if (seen.size === robots.length) { ans = t; break; }
}
console.log(ans);
