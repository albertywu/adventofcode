// Dijkstra over (cell, direction) states from S and, on the reversed graph, from E.
// Part 2 counts tiles whose forward + backward distance sums to the best score.
const fs = require("fs");
const g = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(l => l);
const H = g.length, W = g[0].length;
const DIRS = [[0, 1], [1, 0], [0, -1], [-1, 0]];
let S, E;
for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
  if (g[y][x] === "S") S = [y, x];
  if (g[y][x] === "E") E = [y, x];
}

class Heap {
  constructor() { this.a = []; }
  push(v) {
    const a = this.a; a.push(v);
    let i = a.length - 1;
    while (i > 0) { const p = (i - 1) >> 1; if (a[p][0] <= a[i][0]) break; [a[p], a[i]] = [a[i], a[p]]; i = p; }
  }
  pop() {
    const a = this.a, top = a[0], last = a.pop();
    if (a.length) {
      a[0] = last;
      let i = 0;
      for (;;) {
        let l = 2 * i + 1, r = l + 1, m = i;
        if (l < a.length && a[l][0] < a[m][0]) m = l;
        if (r < a.length && a[r][0] < a[m][0]) m = r;
        if (m === i) break;
        [a[m], a[i]] = [a[i], a[m]]; i = m;
      }
    }
    return top;
  }
  get size() { return this.a.length; }
}

const key = (y, x, d) => (y * W + x) * 4 + d;
function dijkstra(starts, reverse) {
  const dist = new Map(), pq = new Heap();
  for (const s of starts) pq.push([0, ...s]);
  while (pq.size) {
    const [c, y, x, d] = pq.pop();
    const k = key(y, x, d);
    if (dist.has(k)) continue;
    dist.set(k, c);
    let [dy, dx] = DIRS[d];
    if (reverse) { dy = -dy; dx = -dx; }
    const ny = y + dy, nx = x + dx;
    if (g[ny][nx] !== "#") pq.push([c + 1, ny, nx, d]);
    pq.push([c + 1000, y, x, (d + 1) % 4]);
    pq.push([c + 1000, y, x, (d + 3) % 4]);
  }
  return dist;
}

const fwd = dijkstra([[S[0], S[1], 0]], false);
let best = Infinity;
for (let d = 0; d < 4; d++) best = Math.min(best, fwd.get(key(E[0], E[1], d)) ?? Infinity);
const bwd = dijkstra([0, 1, 2, 3].map(d => [E[0], E[1], d]), true);
const tiles = new Set();
for (const [k, c] of fwd) if (c + (bwd.get(k) ?? Infinity) === best) tiles.add(k >> 2);
console.log(best);
console.log(tiles.size);
