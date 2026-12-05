// Erosion levels computed on a dense grid. Part 1: sum of region types in the target rectangle.
// Part 2: A* over (x, y, tool); tool t is allowed in a region of type k iff t != k
// (0 = neither, 1 = torch, 2 = climbing gear; types 0 rocky, 1 wet, 2 narrow).
// The grid is capped at `cap`; any state outside costs >= cap to reach, so if the answer is
// <= cap the cap cannot have mattered, otherwise the cap is doubled and the search repeated.
const fs = require('fs');

function build(depth, n, tx, ty) {
  const ero = Array.from({ length: n }, () => new Array(n).fill(0));
  const typ = Array.from({ length: n }, () => new Array(n).fill(0));
  for (let y = 0; y < n; y++)
    for (let x = 0; x < n; x++) {
      let gi;
      if ((x === 0 && y === 0) || (x === tx && y === ty)) gi = 0;
      else if (y === 0) gi = x * 16807;
      else if (x === 0) gi = y * 48271;
      else gi = ero[y][x - 1] * ero[y - 1][x];
      ero[y][x] = (gi + depth) % 20183;
      typ[y][x] = ero[y][x] % 3;
    }
  return typ;
}

// Minimal binary heap keyed on element[0].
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

function search(typ, n, tx, ty) {
  const h = (x, y, t) => Math.abs(x - tx) + Math.abs(y - ty) + (t !== 1 ? 7 : 0);
  const best = new Int32Array(n * n * 3).fill(1 << 30);
  const idx = (x, y, t) => (y * n + x) * 3 + t;
  best[idx(0, 0, 1)] = 0;
  const pq = new Heap();
  pq.push([h(0, 0, 1), 0, 0, 0, 1]);
  while (pq.size) {
    const [, g, x, y, t] = pq.pop();
    if (x === tx && y === ty && t === 1) return g;
    if (best[idx(x, y, t)] < g) continue;
    const nxt = [[x, y, 3 - t - typ[y][x], g + 7]];
    for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
      const nx = x + dx, ny = y + dy;
      if (nx >= 0 && nx < n && ny >= 0 && ny < n && t !== typ[ny][nx]) nxt.push([nx, ny, t, g + 1]);
    }
    for (const [nx, ny, nt, ng] of nxt) {
      if (ng < best[idx(nx, ny, nt)]) {
        best[idx(nx, ny, nt)] = ng;
        pq.push([ng + h(nx, ny, nt), ng, nx, ny, nt]);
      }
    }
  }
  return null;
}

const text = fs.readFileSync(process.argv[2] || 'input.txt', 'utf8').split(/\s+/).filter(s => s);
const depth = parseInt(text[1]);
const [tx, ty] = text[3].split(',').map(Number);
let cap = 2 * Math.max(tx, ty) + 10, typ, ans;
for (;;) {
  typ = build(depth, cap + 1, tx, ty);
  ans = search(typ, cap + 1, tx, ty);
  if (ans !== null && ans <= cap) break;
  cap *= 2;
}
let sum = 0;
for (let y = 0; y <= ty; y++) for (let x = 0; x <= tx; x++) sum += typ[y][x];
console.log(sum);
console.log(ans);
