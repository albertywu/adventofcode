const fs = require("fs");

// Part 2 anchors (light ID -> x,y) and the light to locate; argv override them.
let ANCHORS = [[1, 47, 30], [2, 29, 59], [3, 56, 35]];
let TARGET = 2026;
// The 8 rotations/flips of the grid as (row, col) -> (x, y) linear maps.
const ORIENTS = [[1, 0, 0, 1], [0, 1, 1, 0], [-1, 0, 0, 1], [0, -1, 1, 0],
  [1, 0, 0, -1], [0, 1, -1, 0], [-1, 0, 0, -1], [0, -1, -1, 0]];

function parse(path) {
  const adj = new Map();
  const add = (a, b) => { if (!adj.has(a)) adj.set(a, new Set()); adj.get(a).add(b); };
  for (const line of fs.readFileSync(path, "utf8").split(/\s+/).filter(Boolean)) {
    const [a, rest] = line.split("-");
    for (const b of rest.split(",")) { add(+a, +b); add(+b, +a); }
  }
  return adj;
}

function bfs(adj, s) {
  const d = new Map([[s, 0]]);
  const q = [s];
  for (let i = 0; i < q.length; i++) {
    const u = q[i];
    for (const v of adj.get(u)) if (!d.has(v)) { d.set(v, d.get(u) + 1); q.push(v); }
  }
  return d;
}

// Map each light to [row, col] by distances from two corners on one side.
function layout(adj) {
  const n = Math.round(Math.sqrt(adj.size));
  const corners = [...adj.keys()].filter((k) => adj.get(k).size === 2).sort((a, b) => a - b);
  const d0 = bfs(adj, corners[0]);
  const c1 = corners.find((c) => d0.get(c) === n - 1);
  const d1 = bfs(adj, c1);
  const pos = new Map();
  for (const k of adj.keys()) {
    const r = (d0.get(k) + d1.get(k) - (n - 1)) / 2;
    pos.set(k, [r, d0.get(k) - r]);
  }
  return [n, pos];
}

function place(pos, anchors, target) {
  for (const [a, b, c, d] of ORIENTS) {
    const f = (p) => [a * p[0] + b * p[1], c * p[0] + d * p[1]];
    const [i0, x0, y0] = anchors[0];
    const [fx, fy] = f(pos.get(i0));
    const tx = x0 - fx, ty = y0 - fy;
    if (anchors.every(([i, x, y]) => { const [px, py] = f(pos.get(i)); return px + tx === x && py + ty === y; })) {
      const [x, y] = f(pos.get(target));
      return `${x + tx},${y + ty}`;
    }
  }
  throw new Error("no orientation fits the anchors");
}

const argv = process.argv.slice(2);
const adj = parse(argv[0] || "input.txt");
if (argv.length >= 5) {
  ANCHORS = [0, 1, 2].map((i) => [i + 1, ...argv[1 + i].split(",").map(Number)]);
  TARGET = +argv[4];
}
const [n, pos] = layout(adj);
const h = (n - 1) / 2;
for (const [k, [r, c]] of pos) if (r === h && c === h) console.log(k);
console.log(place(pos, ANCHORS, TARGET));
