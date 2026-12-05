// Rasterize each segment onto a grid of counters; count cells covered >= 2 times (axis-aligned only, then with diagonals).
const segs = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean)
  .map((l) => l.match(/\d+/g).map(Number));

function overlaps(diagonals) {
  const g = new Map();
  for (const [x1, y1, x2, y2] of segs) {
    const dx = Math.sign(x2 - x1), dy = Math.sign(y2 - y1);
    if (dx && dy && !diagonals) continue;
    const n = Math.max(Math.abs(x2 - x1), Math.abs(y2 - y1));
    for (let i = 0; i <= n; i++) {
      const k = (x1 + i * dx) * 10000 + (y1 + i * dy);
      g.set(k, (g.get(k) || 0) + 1);
    }
  }
  let c = 0;
  for (const v of g.values()) if (v >= 2) c++;
  return c;
}
console.log(overlaps(false));
console.log(overlaps(true));
