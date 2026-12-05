// Day 22: part 1 wraps within the flat map. Part 2 folds the net into a cube: BFS over the 50x50 faces rolling a 3D
// frame (normal, right, down) from face to face; leaving a face, the neighbour is the face whose normal equals the
// direction of travel, and the position along the shared edge is matched via the edge's 3D direction.
const fs = require("fs");
const raw = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n");
const sep = raw.indexOf("");
const H = sep;
const W = Math.max(...raw.slice(0, sep).map(r => r.length));
const grid = raw.slice(0, sep).map(r => r.padEnd(W));
const path = raw[sep + 1].match(/\d+|[LR]/g);
let tiles = 0;
for (const r of grid) for (const c of r) if (c !== " ") tiles++;
const N = Math.round(Math.sqrt(tiles / 6));

const neg = v => v.map(x => -x);
const eq = (a, b) => a[0] === b[0] && a[1] === b[1] && a[2] === b[2];
const frames = new Map(); // "fr,fc" -> [n, r, d]
const start = [0, Math.floor(grid[0].search(/\S/) / N)];
frames.set(start.join(), [[0, 0, 1], [1, 0, 0], [0, 1, 0]]);
const queue = [start];
for (let h = 0; h < queue.length; h++) {
  const [fr, fc] = queue[h];
  const [n, r, d] = frames.get(queue[h].join());
  const cands = [[0, 1, [r, neg(n), d]], [0, -1, [neg(r), n, d]], [1, 0, [d, r, neg(n)]], [-1, 0, [neg(d), r, n]]];
  for (const [dr, dc, nw] of cands) {
    const nb = [fr + dr, fc + dc];
    if (!frames.has(nb.join()) && nb[0] >= 0 && nb[1] >= 0 && nb[0] * N < H && nb[1] * N < W && grid[nb[0] * N][nb[1] * N] !== " ") {
      frames.set(nb.join(), nw);
      queue.push(nb);
    }
  }
}
const DR = [[0, 1], [1, 0], [0, -1], [-1, 0]];
const vec = (fm, f) => [fm[1], fm[2], neg(fm[1]), neg(fm[2])][f];
const inside = (r, c) => r >= 0 && r < H && c >= 0 && c < W && grid[r][c] !== " ";

function stepFlat(r, c, f) {
  const [dr, dc] = DR[f];
  let nr = r + dr, nc = c + dc;
  if (!inside(nr, nc)) {
    nr = r; nc = c;
    while (inside(nr - dr, nc - dc)) { nr -= dr; nc -= dc; }
  }
  return [nr, nc, f];
}

function stepCube(r, c, f) {
  const [dr, dc] = DR[f];
  const nr = r + dr, nc = c + dc;
  if (inside(nr, nc)) return [nr, nc, f];
  const face = [Math.floor(r / N), Math.floor(c / N)];
  const fm = frames.get(face.join());
  const [fn, fR, fD] = fm;
  const travel = vec(fm, f);
  let target;
  for (const [k, g] of frames) if (eq(g[0], travel)) target = k;
  const gm = frames.get(target);
  const [, gR, gD] = gm;
  let nf = -1;
  for (let k = 0; k < 4; k++) if (eq(vec(gm, k), neg(fn))) nf = k;
  const edge = [fR, neg(fR), fD, neg(fD)].find(v => !eq(v, travel) && !eq(v, neg(travel)));
  const lr = r % N, lc = c % N;
  const t = eq(edge, fR) ? lc : eq(edge, neg(fR)) ? N - 1 - lc : eq(edge, fD) ? lr : N - 1 - lr;
  const alongR = eq(edge, gD) ? t : N - 1 - t;
  const alongC = eq(edge, gR) ? t : N - 1 - t;
  let rr, cc;
  if (nf === 0) { rr = alongR; cc = 0; }
  else if (nf === 2) { rr = alongR; cc = N - 1; }
  else if (nf === 1) { rr = 0; cc = alongC; }
  else { rr = N - 1; cc = alongC; }
  const [tr, tc] = target.split(",").map(Number);
  return [tr * N + rr, tc * N + cc, nf];
}

function walk(step) {
  let r = 0, c = grid[0].indexOf("."), f = 0;
  for (const tok of path) {
    if (tok === "L") f = (f + 3) % 4;
    else if (tok === "R") f = (f + 1) % 4;
    else for (let i = 0; i < +tok; i++) {
      const [nr, nc, nf] = step(r, c, f);
      if (grid[nr][nc] === "#") break;
      r = nr; c = nc; f = nf;
    }
  }
  return 1000 * (r + 1) + 4 * (c + 1) + f;
}
console.log(walk(stepFlat));
console.log(walk(stepCube));
