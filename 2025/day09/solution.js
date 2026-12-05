// Part 1: max rectangle over all red pairs. Part 2: compress coordinates (breakpoints at v and v+1, so every
// cell is uniformly green or not), classify each cell by its corner tile (on the loop, or inside by ray casting),
// prefix-sum the non-green cells; a rectangle is valid iff it covers zero of them.
const fs = require('fs');
const pts = fs.readFileSync(process.argv[2] || 'input.txt', 'utf8').split('\n').filter(l => l.trim())
  .map(l => l.split(',').map(Number));
const n = pts.length;
const uniq = vals => [...new Set(vals)].sort((a, b) => a - b);
const xs = uniq(pts.flatMap(p => [p[0], p[0] + 1]));
const ys = uniq(pts.flatMap(p => [p[1], p[1] + 1]));
const xi = new Map(xs.map((v, i) => [v, i]));
const yi = new Map(ys.map((v, i) => [v, i]));
const W = xs.length - 1, H = ys.length - 1;

const green = Array.from({ length: H }, () => new Uint8Array(W));
const vert = [];
for (let k = 0; k < n; k++) {
  const [ax, ay] = pts[k], [bx, by] = pts[(k + 1) % n];
  const x0 = Math.min(ax, bx), x1 = Math.max(ax, bx), y0 = Math.min(ay, by), y1 = Math.max(ay, by);
  if (ax === bx) vert.push([ax, y0, y1]);
  for (let cy = yi.get(y0); cy < yi.get(y1 + 1); cy++)
    for (let cx = xi.get(x0); cx < xi.get(x1 + 1); cx++) green[cy][cx] = 1;
}
for (let cy = 0; cy < H; cy++) {
  const py = ys[cy];
  const cross = vert.filter(([, y0, y1]) => y0 <= py && py < y1).map(e => e[0]).sort((a, b) => a - b);
  let k = 0, inside = false;
  for (let cx = 0; cx < W; cx++) {
    while (k < cross.length && cross[k] < xs[cx]) { inside = !inside; k++; }
    if (inside) green[cy][cx] = 1;
  }
}

const pre = Array.from({ length: H + 1 }, () => new Int32Array(W + 1));
for (let y = 0; y < H; y++)
  for (let x = 0; x < W; x++)
    pre[y + 1][x + 1] = pre[y][x + 1] + pre[y + 1][x] - pre[y][x] + (green[y][x] ? 0 : 1);
const bad = (x0, x1, y0, y1) => {
  const a = xi.get(x0), b = xi.get(x1 + 1), c = yi.get(y0), d = yi.get(y1 + 1);
  return pre[d][b] - pre[c][b] - pre[d][a] + pre[c][a];
};

let p1 = 0, p2 = 0;
for (let i = 0; i < n; i++)
  for (let j = i + 1; j < n; j++) {
    const x0 = Math.min(pts[i][0], pts[j][0]), x1 = Math.max(pts[i][0], pts[j][0]);
    const y0 = Math.min(pts[i][1], pts[j][1]), y1 = Math.max(pts[i][1], pts[j][1]);
    const a = (x1 - x0 + 1) * (y1 - y0 + 1); // < 2^53
    if (a > p1) p1 = a;
    if (a > p2 && bad(x0, x1, y0, y1) === 0) p2 = a;
  }
console.log(String(p1));
console.log(String(p2));
