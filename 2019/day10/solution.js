// Part 1: count distinct reduced directions from each asteroid. Part 2: from the best one, sweep
// clockwise from "up", vaporizing the nearest asteroid per direction each rotation; take the 200th.
const fs = require("fs");
const grid = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean);
const rocks = [];
grid.forEach((row, y) => [...row].forEach((c, x) => { if (c === "#") rocks.push([x, y]); }));

const gcd = (a, b) => (b === 0 ? a : gcd(b, a % b));
function direction(a, b) {
  const dx = b[0] - a[0], dy = b[1] - a[1];
  const g = gcd(Math.abs(dx), Math.abs(dy));
  return [dx / g, dy / g];
}
const key = (d) => d[0] + "," + d[1];
const visible = (a) => new Set(rocks.filter((b) => b !== a).map((b) => key(direction(a, b)))).size;

let best = rocks[0], bestCount = 0;
for (const a of rocks) {
  const v = visible(a);
  if (v > bestCount) { bestCount = v; best = a; }
}
console.log(bestCount);

const byDir = new Map();
for (const b of rocks) {
  if (b === best) continue;
  const d = direction(best, b);
  if (!byDir.has(key(d))) byDir.set(key(d), { d, list: [] });
  byDir.get(key(d)).list.push(b);
}
const dist = (b) => Math.abs(b[0] - best[0]) + Math.abs(b[1] - best[1]);
for (const g of byDir.values()) g.list.sort((p, q) => dist(q) - dist(p)); // nearest last
const angle = (d) => (Math.atan2(d[0], -d[1]) + 2 * Math.PI) % (2 * Math.PI);
const order = [...byDir.values()].sort((p, q) => angle(p.d) - angle(q.d));
let count = 0;
for (;;) {
  for (const g of order) {
    if (g.list.length) {
      const [x, y] = g.list.pop();
      if (++count === 200) { console.log(x * 100 + y); process.exit(0); }
    }
  }
}
