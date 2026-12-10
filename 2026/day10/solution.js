// Each robot lives in its own walled-off section of the region, with its own shelter.
// Part 1: robots move independently, so the answer per region is a min-cost assignment of
// robots to shelters by maze distance (bitmask DP).
// Part 2: one broadcast moves every robot, so search the joint state (one cell per robot)
// with A*. The heuristic is the largest exact broadcast distance of any 3 robots (or all
// of them, if fewer): a reverse BFS over those robots' joint states. It never
// overestimates, because the full group needs at least as many instructions as any subset.
const fs = require("fs");

const DIRS = [[-1, 0], [1, 0], [0, -1], [0, 1]];
const SUBSET = 3;

function bfs(g, [sr, sc]) {
  const dist = new Map([[sr * 1000 + sc, 0]]);
  const q = [[sr, sc]];
  for (let i = 0; i < q.length; i++) {
    const [r, c] = q[i];
    for (const [dr, dc] of DIRS) {
      const nr = r + dr, nc = c + dc, k = nr * 1000 + nc;
      if (nr >= 0 && nr < g.length && nc >= 0 && nc < g[0].length && g[nr][nc] !== "#" && !dist.has(k)) {
        dist.set(k, dist.get(r * 1000 + c) + 1);
        q.push([nr, nc]);
      }
    }
  }
  return dist;
}

const find = (g, ch) => g.flatMap((row, r) => [...row].flatMap((x, c) => (x === ch ? [[r, c]] : [])));

// Fewest single-robot instructions: min-cost robot -> shelter assignment.
function assignmentCost(g) {
  const shelters = find(g, "S");
  const d = find(g, "@").map((rb) => { const dist = bfs(g, rb); return shelters.map(([r, c]) => dist.get(r * 1000 + c)); });
  let dp = new Map([[0, 0]]);
  for (const row of d) {
    const nxt = new Map();
    for (const [mask, v] of dp) {
      row.forEach((dj, j) => {
        if (dj !== undefined && !((mask >> j) & 1)) {
          const m = mask | (1 << j);
          if (!nxt.has(m) || v + dj < nxt.get(m)) nxt.set(m, v + dj);
        }
      });
    }
    dp = nxt;
  }
  return Math.min(...dp.values());
}

// Per robot: {start, trans[cell][dir], shelter, size}, cells numbered per section.
function sections(g) {
  return find(g, "@").map((rb) => {
    const cells = [...bfs(g, rb).keys()].sort((a, b) => a - b);
    const idx = new Map(cells.map((k, i) => [k, i]));
    const trans = cells.map((k, i) => DIRS.map(([dr, dc]) => {
      const n = idx.get((Math.floor(k / 1000) + dr) * 1000 + (k % 1000) + dc);
      return n === undefined ? i : n;
    }));
    const shelters = cells.filter((k) => g[Math.floor(k / 1000)][k % 1000] === "S").map((k) => idx.get(k));
    if (shelters.length !== 1) throw new Error("expected one shelter per robot section");
    return { start: idx.get(rb[0] * 1000 + rb[1]), trans, shelter: shelters[0], size: cells.length };
  });
}

function encode(values, sizes) {
  let v = 0;
  for (let i = 0; i < values.length; i++) v = v * sizes[i] + values[i];
  return v;
}

function combinations(n, k) {
  const out = [];
  const rec = (start, cur) => {
    if (cur.length === k) { out.push([...cur]); return; }
    for (let i = start; i < n; i++) { cur.push(i); rec(i + 1, cur); cur.pop(); }
  };
  rec(0, []);
  return out;
}

// Exact broadcast distance to the goal for every joint state of the robots in sub.
function subsetTable(secs, sub) {
  const sizes = sub.map((k) => secs[k].size);
  const n = sizes.reduce((a, b) => a * b, 1);
  const preds = Array.from({ length: n }, () => []);
  for (let v = 0; v < n; v++) {
    const state = new Array(sizes.length);
    let rest = v;
    for (let i = sizes.length - 1; i >= 0; i--) { state[i] = rest % sizes[i]; rest = Math.floor(rest / sizes[i]); }
    for (let d = 0; d < 4; d++) preds[encode(sub.map((k, i) => secs[k].trans[state[i]][d]), sizes)].push(v);
  }
  const dist = new Int32Array(n).fill(-1);
  const goal = encode(sub.map((k) => secs[k].shelter), sizes);
  dist[goal] = 0;
  const q = [goal];
  for (let i = 0; i < q.length; i++) {
    for (const u of preds[q[i]]) if (dist[u] < 0) { dist[u] = dist[q[i]] + 1; q.push(u); }
  }
  return { sub, sizes, dist };
}

class Heap { // min-heap of [f, g, state]
  constructor() { this.a = []; }
  get size() { return this.a.length; }
  push(x) {
    const a = this.a; a.push(x);
    for (let i = a.length - 1; i > 0;) {
      const p = (i - 1) >> 1;
      if (a[p][0] <= a[i][0]) break;
      [a[p], a[i]] = [a[i], a[p]]; i = p;
    }
  }
  pop() {
    const a = this.a, top = a[0], last = a.pop();
    if (a.length) {
      a[0] = last;
      for (let i = 0; ;) {
        const l = 2 * i + 1, r = l + 1;
        let m = i;
        if (l < a.length && a[l][0] < a[m][0]) m = l;
        if (r < a.length && a[r][0] < a[m][0]) m = r;
        if (m === i) break;
        [a[m], a[i]] = [a[i], a[m]]; i = m;
      }
    }
    return top;
  }
}

// Fewest broadcast instructions: A* over joint robot positions.
function broadcastCost(g) {
  const secs = sections(g), k = secs.length, sizes = secs.map((s) => s.size);
  if (sizes.reduce((a, b) => a * b, 1) >= 2 ** 53) throw new Error("joint state does not fit in a double");
  const tables = combinations(k, Math.min(SUBSET, k)).map((sub) => subsetTable(secs, sub));
  const UNREACHABLE = 1 << 30;
  const h = (state) => {
    let best = 0;
    for (const { sub, sizes: ss, dist } of tables) {
      const d = dist[encode(sub.map((i) => state[i]), ss)];
      best = Math.max(best, d >= 0 ? d : UNREACHABLE);
    }
    return best;
  };
  const start = secs.map((s) => s.start), goalKey = encode(secs.map((s) => s.shelter), sizes);
  const bestG = new Map([[encode(start, sizes), 0]]);
  const pq = new Heap();
  pq.push([h(start), 0, start]);
  while (pq.size) {
    const [, gc, state] = pq.pop();
    const key = encode(state, sizes);
    if (bestG.get(key) !== gc) continue;
    if (key === goalKey) return gc;
    for (let d = 0; d < 4; d++) {
      const nxt = state.map((x, i) => secs[i].trans[x][d]);
      const nk = encode(nxt, sizes);
      if (gc + 1 < (bestG.has(nk) ? bestG.get(nk) : UNREACHABLE)) {
        bestG.set(nk, gc + 1);
        pq.push([gc + 1 + h(nxt), gc + 1, nxt]);
      }
    }
  }
  throw new Error("robots can never all be sheltered");
}

const regions = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n").map((r) => r.split("\n"));
let p1 = 1, p2 = 1;
for (const g of regions) { p1 *= assignmentCost(g); p2 *= broadcastCost(g); }
console.log(p1);
console.log(p2);
