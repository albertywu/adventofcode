// Part 1: count viable pairs. Part 2: BFS over (empty node, goal data) positions; huge nodes act as walls.
const fs = require("fs");
const path = process.argv[2] || "input.txt";
const nodes = new Map();
for (const l of fs.readFileSync(path, "utf8").split("\n")) {
  const m = l.match(/node-x(\d+)-y(\d+)\s+(\d+)T\s+(\d+)T\s+(\d+)T/);
  if (m) nodes.set(`${m[1]},${m[2]}`, { x: +m[1], y: +m[2], size: +m[3], used: +m[4], avail: +m[5] });
}
const all = [...nodes.values()];
let pairs = 0;
for (const a of all) for (const b of all) if (a !== b && a.used > 0 && a.used <= b.avail) pairs++;
console.log(pairs);

const empty = all.find((n) => n.used === 0);
const wall = new Set(all.filter((n) => n.used > empty.size).map((n) => `${n.x},${n.y}`));
const W = Math.max(...all.map((n) => n.x));
const key = (ex, ey, gx, gy) => `${ex},${ey},${gx},${gy}`;
const seen = new Set([key(empty.x, empty.y, W, 0)]);
let q = [[empty.x, empty.y, W, 0]];
let d = 0, ans = -1;
outer: while (q.length) {
  const nq = [];
  for (const [ex, ey, gx, gy] of q) {
    if (gx === 0 && gy === 0) { ans = d; break outer; }
    for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
      const nx = ex + dx, ny = ey + dy, k = `${nx},${ny}`;
      if (!nodes.has(k) || wall.has(k)) continue;
      const hit = nx === gx && ny === gy;
      const s = key(nx, ny, hit ? ex : gx, hit ? ey : gy);
      if (!seen.has(s)) { seen.add(s); nq.push([nx, ny, hit ? ex : gx, hit ? ey : gy]); }
    }
  }
  q = nq;
  d++;
}
console.log(ans);
