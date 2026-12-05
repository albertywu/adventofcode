// Day 24: part 1 iterates the flat 5x5 automaton until a layout repeats (biodiversity = bit mask).
// Part 2 is the same rules on recursively nested grids, tracked as a sparse set of (x, y, level) bugs.
const fs = require("fs");

const MINUTES = 200;
const rows = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n");
const start = [];
for (let y = 0; y < 5; y++) for (let x = 0; x < 5; x++) if (rows[y][x] === "#") start.push([x, y]);
const DIRS = [[1, 0], [-1, 0], [0, 1], [0, -1]];
const enc = ([x, y, l = 0]) => `${x},${y},${l}`;

function step(bugs, neighbors) {
  const counts = new Map(), cells = new Map();
  for (const b of bugs.values())
    for (const n of neighbors(b)) { const k = enc(n); counts.set(k, (counts.get(k) || 0) + 1); cells.set(k, n); }
  const next = new Map();
  for (const [k, c] of counts) if (c === 1 || (c === 2 && !bugs.has(k))) next.set(k, cells.get(k));
  return next;
}

const flatNeighbors = ([x, y]) =>
  DIRS.map(([dx, dy]) => [x + dx, y + dy]).filter(([nx, ny]) => nx >= 0 && nx < 5 && ny >= 0 && ny < 5);

function recNeighbors([x, y, l]) {
  const out = [];
  for (const [dx, dy] of DIRS) {
    const nx = x + dx, ny = y + dy;
    if (nx < 0 || nx > 4 || ny < 0 || ny > 4) out.push([2 + dx, 2 + dy, l - 1]);
    else if (nx === 2 && ny === 2)
      for (let i = 0; i < 5; i++) out.push(dx ? [dx > 0 ? 0 : 4, i, l + 1] : [i, dy > 0 ? 0 : 4, l + 1]);
    else out.push([nx, ny, l]);
  }
  return out;
}

let bugs = new Map(start.map((c) => [enc(c), c]));
const seen = new Set();
for (;;) {
  const key = [...bugs.keys()].sort().join("|");
  if (seen.has(key)) break;
  seen.add(key);
  bugs = step(bugs, flatNeighbors);
}
let rating = 0;
for (const [x, y] of bugs.values()) rating += 2 ** (y * 5 + x);
console.log(rating);

bugs = new Map(start.filter(([x, y]) => x !== 2 || y !== 2).map(([x, y]) => [enc([x, y, 0]), [x, y, 0]]));
for (let i = 0; i < MINUTES; i++) bugs = step(bugs, recNeighbors);
console.log(bugs.size);
