// Day 17: Dijkstra over (row, col, axis of last move); each step turns 90 degrees and slides lo..hi cells.
const fs = require("fs");
const grid = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n").map(l => [...l].map(Number));
const H = grid.length, W = grid[0].length;

class Heap {
  constructor() { this.a = []; }
  push(x) {
    const a = this.a; a.push(x);
    let i = a.length - 1;
    while (i > 0) { const p = (i - 1) >> 1; if (a[p][0] <= a[i][0]) break; [a[p], a[i]] = [a[i], a[p]]; i = p; }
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

function solve(lo, hi) {
  const done = new Uint8Array(H * W * 2);
  const pq = new Heap();
  pq.push([0, 0, 0, 0]); pq.push([0, 0, 0, 1]); // cost, r, c, axis (0 vertical, 1 horizontal)
  while (pq.size) {
    const [d, r, c, ax] = pq.pop();
    const key = (r * W + c) * 2 + ax;
    if (done[key]) continue;
    done[key] = 1;
    if (r === H - 1 && c === W - 1) return d;
    for (const sign of [-1, 1]) {
      let cost = d;
      for (let k = 1; k <= hi; k++) {
        const nr = ax === 0 ? r : r + sign * k, nc = ax === 0 ? c + sign * k : c;
        if (nr < 0 || nr >= H || nc < 0 || nc >= W) break;
        cost += grid[nr][nc];
        if (k >= lo && !done[(nr * W + nc) * 2 + 1 - ax]) pq.push([cost, nr, nc, 1 - ax]);
      }
    }
  }
}
console.log(solve(1, 3));
console.log(solve(4, 10));
