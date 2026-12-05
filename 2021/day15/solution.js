// Dijkstra with a binary heap from top-left to bottom-right; part 2 tiles the grid 5x5 with risk wrapping 9 -> 1.
const fs = require("fs");

class Heap {
  constructor() { this.a = []; }
  push(item) {
    const a = this.a; a.push(item);
    let i = a.length - 1;
    while (i > 0) {
      const p = (i - 1) >> 1;
      if (a[p][0] <= a[i][0]) break;
      [a[p], a[i]] = [a[i], a[p]]; i = p;
    }
  }
  pop() {
    const a = this.a, top = a[0], last = a.pop();
    if (a.length) {
      a[0] = last;
      let i = 0;
      for (;;) {
        let m = i; const l = 2 * i + 1, r = l + 1;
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

function lowestRisk(grid) {
  const h = grid.length, w = grid[0].length;
  const dist = Array.from({ length: h }, () => new Array(w).fill(Infinity));
  dist[0][0] = 0;
  const pq = new Heap();
  pq.push([0, 0, 0]);
  while (pq.size) {
    const [d, y, x] = pq.pop();
    if (y === h - 1 && x === w - 1) return d;
    if (d > dist[y][x]) continue;
    for (const [dy, dx] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
      const ny = y + dy, nx = x + dx;
      if (ny >= 0 && ny < h && nx >= 0 && nx < w && d + grid[ny][nx] < dist[ny][nx]) {
        dist[ny][nx] = d + grid[ny][nx];
        pq.push([dist[ny][nx], ny, nx]);
      }
    }
  }
}

const grid = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n").map((l) => [...l].map(Number));
const h = grid.length, w = grid[0].length;
const big = [];
for (let y = 0; y < 5 * h; y++) {
  const row = [];
  for (let x = 0; x < 5 * w; x++) row.push(((grid[y % h][x % w] + Math.floor(y / h) + Math.floor(x / w) - 1) % 9) + 1);
  big.push(row);
}
console.log(lowestRisk(grid));
console.log(lowestRisk(big));
