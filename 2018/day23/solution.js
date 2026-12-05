// Part 1: count bots within strongest bot's radius. Part 2: best-first octree subdivision keyed by
// (-bots in range, min distance to origin, size); the first unit cell popped is optimal.
const fs = require("fs");
const path = process.argv[2] || "input.txt";
const bots = fs.readFileSync(path, "utf8").split("\n").filter(l => l.trim())
  .map(l => l.match(/-?\d+/g).map(Number));
let st = bots[0];
for (const b of bots) if (b[3] > st[3]) st = b;
const [sx, sy, sz, sr] = st;
const p1 = bots.filter(([x, y, z]) => Math.abs(x - sx) + Math.abs(y - sy) + Math.abs(z - sz) <= sr).length;

const gap = (lo, hi, v) => (v < lo ? lo - v : v > hi ? v - hi : 0);
const count = (x, y, z, s) => {
  let n = 0;
  for (const [bx, by, bz, r] of bots)
    if (gap(x, x + s - 1, bx) + gap(y, y + s - 1, by) + gap(z, z + s - 1, bz) <= r) n++;
  return n;
};
const mind = (x, y, z, s) => gap(x, x + s - 1, 0) + gap(y, y + s - 1, 0) + gap(z, z + s - 1, 0);

// min-heap of [negcount, dist, size, x, y, z]
const heap = [];
const less = (a, b) => { for (let i = 0; i < 3; i++) if (a[i] !== b[i]) return a[i] < b[i]; return false; };
function push(e) {
  heap.push(e);
  let i = heap.length - 1;
  while (i > 0) {
    const p = (i - 1) >> 1;
    if (!less(heap[i], heap[p])) break;
    [heap[i], heap[p]] = [heap[p], heap[i]];
    i = p;
  }
}
function pop() {
  const top = heap[0], last = heap.pop();
  if (heap.length) {
    heap[0] = last;
    let i = 0;
    for (;;) {
      let m = i;
      const l = 2 * i + 1, r = l + 1;
      if (l < heap.length && less(heap[l], heap[m])) m = l;
      if (r < heap.length && less(heap[r], heap[m])) m = r;
      if (m === i) break;
      [heap[i], heap[m]] = [heap[m], heap[i]];
      i = m;
    }
  }
  return top;
}

let ext = 0;
for (const [x, y, z, r] of bots) ext = Math.max(ext, Math.abs(x) + r, Math.abs(y) + r, Math.abs(z) + r);
let size = 1;
while (size <= 2 * ext) size *= 2;
const o = -size / 2;
push([-count(o, o, o, size), mind(o, o, o, size), size, o, o, o]);
let p2 = null;
while (heap.length) {
  const [nc, d, s, x, y, z] = pop();
  if (s === 1) { p2 = d; break; }
  const h = s / 2;
  for (const dx of [0, h]) for (const dy of [0, h]) for (const dz of [0, h]) {
    const cx = x + dx, cy = y + dy, cz = z + dz;
    push([-count(cx, cy, cz, h), mind(cx, cy, cz, h), h, cx, cy, cz]);
  }
}
console.log(p1);
console.log(p2);
