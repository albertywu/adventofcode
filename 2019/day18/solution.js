// Day 18: reduce the maze to a graph of starts + keys (BFS gives distance and doors on the way), then Dijkstra
// over (robot positions, collected keys). Part 2 splits the vault into four quadrants around the start.
const fs = require("fs");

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
}

function solve(grid) {
  const H = grid.length, W = grid[0].length;
  const starts = [], keyPos = {};
  for (let y = 0; y < H; y++)
    for (let x = 0; x < W; x++) {
      const c = grid[y][x];
      if (c === "@") starts.push([x, y]);
      else if (c >= "a" && c <= "z") keyPos[c] = [x, y];
    }
  const names = Object.keys(keyPos).sort();
  const R = starts.length, K = names.length;
  const sources = [...starts, ...names.map((k) => keyPos[k])];

  const edges = (src) => {
    const seen = new Map([[src[0] + "," + src[1], [0, 0]]]);
    const q = [src], out = [];
    for (let h = 0; h < q.length; h++) {
      const p = q[h], [d, need] = seen.get(p[0] + "," + p[1]);
      const c = grid[p[1]][p[0]];
      if (h > 0 && c >= "a" && c <= "z") out.push([names.indexOf(c), d, need]);
      for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
        const nx = p[0] + dx, ny = p[1] + dy, ch = grid[ny][nx], k = nx + "," + ny;
        if (ch === "#" || seen.has(k)) continue;
        let nn = need;
        if (ch >= "A" && ch <= "Z" && names.includes(ch.toLowerCase())) nn |= 1 << names.indexOf(ch.toLowerCase());
        seen.set(k, [d + 1, nn]);
        q.push([nx, ny]);
      }
    }
    return out;
  };
  const graph = sources.map(edges);
  const full = 2 ** K - 1, SHIFT = 2 ** K;
  // state key = mask + 2^K * (positions packed in base 32)
  const encode = (pos, mask) => { let v = 0; for (let i = R - 1; i >= 0; i--) v = v * 32 + pos[i]; return v * SHIFT + mask; };
  const best = new Map();
  const startPos = [...Array(R).keys()];
  best.set(encode(startPos, 0), 0);
  const heap = new Heap();
  heap.push([0, startPos, 0]);
  while (heap.a.length) {
    const [d, pos, mask] = heap.pop();
    if (best.get(encode(pos, mask)) !== d) continue;
    if (mask === full) return d;
    for (let i = 0; i < R; i++)
      for (const [k, dist, need] of graph[pos[i]]) {
        if ((mask >> k) & 1 || (need & ~mask) !== 0) continue;
        const np = pos.slice(); np[i] = R + k;
        const nm = mask | (1 << k), nd = d + dist, ek = encode(np, nm);
        if (!best.has(ek) || nd < best.get(ek)) { best.set(ek, nd); heap.push([nd, np, nm]); }
      }
  }
}

const grid = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n");
console.log(solve(grid));
let sx = 0, sy = 0;
grid.forEach((row, y) => { const x = row.indexOf("@"); if (x >= 0) { sx = x; sy = y; } });
const rows = grid.map((r) => r.split(""));
[[-1, "@#@"], [0, "###"], [1, "@#@"]].forEach(([dy, row]) => { for (let i = 0; i < 3; i++) rows[sy + dy][sx - 1 + i] = row[i]; });
console.log(solve(rows.map((r) => r.join(""))));
