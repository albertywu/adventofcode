// Langton-style walk over a sparse map of node states; part 1 has 2 states (10k bursts), part 2 has 4 (10M bursts).
const fs = require("fs");
const rows = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter((l) => l.trim());
// states: 0 clean, 1 weakened, 2 infected, 3 flagged
const OFF = 1 << 12, W = 1 << 13; // coordinates are packed into one int key
const key = (x, y) => (y + OFF) * W + (x + OFF);
const start = new Map();
rows.forEach((row, y) => [...row.trim()].forEach((ch, x) => { if (ch === "#") start.set(key(x, y), 2); }));
const cx = Math.floor(rows[0].trim().length / 2), cy = Math.floor(rows.length / 2);

function run(bursts, part2) {
  const grid = new Map(start);
  let x = cx, y = cy, dx = 0, dy = -1, infected = 0;
  for (let i = 0; i < bursts; i++) {
    const k = key(x, y);
    let s = grid.get(k) || 0;
    if (s === 0) [dx, dy] = [dy, -dx];
    else if (s === 2) [dx, dy] = [-dy, dx];
    else if (s === 3) [dx, dy] = [-dx, -dy];
    s = part2 ? (s + 1) % 4 : (s === 0 ? 2 : 0);
    if (s === 2) infected++;
    grid.set(k, s);
    x += dx; y += dy;
  }
  return infected;
}
console.log(run(10000, false));
console.log(run(10000000, true));
