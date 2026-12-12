// The workshop is self-similar: a block of level k is a template grid of level k-1
// blocks, and a level-0 block is a mundane room with one doorway in the middle of each side.
// In this input, along every side of every template only the middle sub-block's outward
// doorway connects to anything inside its block, so every block behaves like a room with
// four central doorways. Summarise a block by the 4x4 shortest distances between its
// doorways (Dijkstra over the template grid of sub-block summaries, 1 step between
// neighbouring blocks) and build up level by level. The workshop is room T after 8
// expansions plus the mundane step: level 9. Day 12 part 2 is the free final star.
// (Distances stay below 2^53.)
const fs = require("fs");

const SIDES = "ULDR";
const STEP = { U: [-1, 0, "D"], D: [1, 0, "U"], L: [0, -1, "R"], R: [0, 1, "L"] };
const LEVELS = 9;

function parse(path) {
  const rooms = new Map();
  const re = /Room "(.)":\n\n([\s\S]*?)(?=\nRoom "|$)/g;
  for (const m of fs.readFileSync(path, "utf8").matchAll(re)) {
    const [template, mundane] = m[2].trim().split("\n\n").map((b) => b.split("\n"));
    rooms.set(m[1], { template, mundane });
  }
  return rooms;
}

const sideCell = (n, side, i) => ({ U: [0, i], D: [n - 1, i], L: [i, 0], R: [i, n - 1] })[side];

// 4x4 doorway distances inside one mundane room (BFS from each doorway).
function mundaneSummary(g) {
  const n = g.length;
  const door = {};
  for (const s of SIDES) {
    const open = [];
    for (let i = 0; i < n; i++) { const [r, c] = sideCell(n, s, i); if (g[r][c] === ".") open.push([r, c]); }
    if (open.length !== 1) throw new Error("expected one doorway per side");
    door[s] = open[0];
  }
  return [...SIDES].map((a) => {
    const dist = new Map([[door[a][0] * n + door[a][1], 0]]);
    const q = [door[a]];
    for (let i = 0; i < q.length; i++) {
      const [r, c] = q[i];
      for (const [dr, dc] of Object.values(STEP)) {
        const nr = r + dr, nc = c + dc;
        if (nr >= 0 && nr < n && nc >= 0 && nc < n && g[nr][nc] === "." && !dist.has(nr * n + nc)) {
          dist.set(nr * n + nc, dist.get(r * n + c) + 1);
          q.push([nr, nc]);
        }
      }
    }
    return [...SIDES].map((b) => (dist.has(door[b][0] * n + door[b][1]) ? dist.get(door[b][0] * n + door[b][1]) : Infinity));
  });
}

const live = (summary, side) => { const a = SIDES.indexOf(side); return summary[a].some((d, b) => b !== a && d < Infinity); };

class Heap { // min-heap of [dist, node]
  constructor() { this.a = []; }
  get size() { return this.a.length; }
  push(x) {
    const a = this.a; a.push(x);
    for (let i = a.length - 1; i > 0;) { const p = (i - 1) >> 1; if (a[p][0] <= a[i][0]) break; [a[p], a[i]] = [a[i], a[p]]; i = p; }
  }
  pop() {
    const a = this.a, top = a[0], last = a.pop();
    if (a.length) {
      a[0] = last;
      for (let i = 0; ;) {
        const l = 2 * i + 1, r = l + 1; let m = i;
        if (l < a.length && a[l][0] < a[m][0]) m = l;
        if (r < a.length && a[r][0] < a[m][0]) m = r;
        if (m === i) break;
        [a[m], a[i]] = [a[i], a[m]]; i = m;
      }
    }
    return top;
  }
}

function nextLevel(rooms, prev) {
  const out = new Map();
  for (const [name, { template: tpl }] of rooms) {
    const n = tpl.length, mid = n >> 1;
    for (const side of SIDES) { // only the middle doorway of each side may lead inside
      for (let i = 0; i < n; i++) {
        const [r, c] = sideCell(n, side, i);
        if (i !== mid && live(prev.get(tpl[r][c]), side)) throw new Error("a non-middle doorway is open; this method does not apply");
      }
    }
    const key = (r, c, s) => (r * n + c) * 4 + SIDES.indexOf(s);
    const port = Object.fromEntries([...SIDES].map((s) => [s, [...sideCell(n, s, mid), s]]));
    out.set(name, [...SIDES].map((a) => {
      const dist = new Map([[key(...port[a]), 0]]);
      const pq = new Heap();
      pq.push([0, port[a]]);
      while (pq.size) {
        const [d, [r, c, s]] = pq.pop();
        if (d > dist.get(key(r, c, s))) continue;
        const m = prev.get(tpl[r][c])[SIDES.indexOf(s)];
        const moves = [];
        for (let b = 0; b < 4; b++) if (SIDES[b] !== s && m[b] < Infinity) moves.push([[r, c, SIDES[b]], m[b]]);
        const [dr, dc, back] = STEP[s];
        if (r + dr >= 0 && r + dr < n && c + dc >= 0 && c + dc < n) moves.push([[r + dr, c + dc, back], 1]);
        for (const [v, w] of moves) {
          const k = key(...v);
          if (d + w < (dist.has(k) ? dist.get(k) : Infinity)) { dist.set(k, d + w); pq.push([d + w, v]); }
        }
      }
      return [...SIDES].map((b) => { const k = key(...port[b]); return dist.has(k) ? dist.get(k) : Infinity; });
    }));
  }
  return out;
}

const rooms = parse(process.argv[2] || "input.txt");
let summary = new Map([...rooms].map(([name, r]) => [name, mundaneSummary(r.mundane)]));
for (let i = 0; i < LEVELS; i++) summary = nextLevel(rooms, summary);
console.log(summary.get("T")[SIDES.indexOf("L")][SIDES.indexOf("R")]);
console.log("*");
