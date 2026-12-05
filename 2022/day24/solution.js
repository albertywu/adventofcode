// Day 24: BFS by minute over the set of reachable cells; a cell is blocked at time t if a blizzard that started in
// its row/column has wrapped onto it (checked with modular arithmetic). Part 2 = start->end->start->end.
const fs = require("fs");
const g = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(l => l);
const H = g.length - 2, W = g[0].length - 2;
const start = [0, g[0].indexOf(".")], end = [H + 1, g[g.length - 1].indexOf(".")];
const mod = (a, m) => ((a % m) + m) % m;

function free(r, c, t) {
  if ((r === start[0] && c === start[1]) || (r === end[0] && c === end[1])) return true;
  if (r < 1 || r > H || c < 1 || c > W) return false;
  const i = r - 1, j = c - 1;
  return g[r][1 + mod(j - t, W)] !== ">" && g[r][1 + mod(j + t, W)] !== "<" &&
    g[1 + mod(i + t, H)][c] !== "^" && g[1 + mod(i - t, H)][c] !== "v";
}

function trip(a, b, t) {
  let cur = new Set([a[0] * 1000 + a[1]]);
  const target = b[0] * 1000 + b[1];
  while (!cur.has(target)) {
    t++;
    const next = new Set();
    for (const key of cur) {
      const r = Math.floor(key / 1000), c = key % 1000;
      for (const [dr, dc] of [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]])
        if (free(r + dr, c + dc, t)) next.add((r + dr) * 1000 + c + dc);
    }
    cur = next;
  }
  return t;
}
const t1 = trip(start, end, 0);
console.log(t1);
console.log(trip(start, end, trip(end, start, t1)));
