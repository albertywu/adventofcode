// Day 16: Floyd-Warshall distances, then DFS over useful valves recording the best pressure per opened-set bitmask;
// part 2 is the best sum over two disjoint masks (me and the elephant).
const fs = require("fs");
const names = [], flow = [], adjNames = [];
for (const line of fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  const m = line.match(/Valve (\w+) has flow rate=(\d+); tunnels? leads? to valves? (.*)/);
  if (!m) continue;
  names.push(m[1]); flow.push(+m[2]); adjNames.push(m[3].trim().split(", "));
}
const n = names.length, INF = 1e9;
const d = Array.from({ length: n }, (_, i) => Array.from({ length: n }, (_, j) => (i === j ? 0 : INF)));
adjNames.forEach((ns, i) => ns.forEach(x => (d[i][names.indexOf(x)] = 1)));
for (let k = 0; k < n; k++) for (let i = 0; i < n; i++) for (let j = 0; j < n; j++)
  if (d[i][k] + d[k][j] < d[i][j]) d[i][j] = d[i][k] + d[k][j];
const useful = [];
for (let i = 0; i < n; i++) if (flow[i] > 0) useful.push(i);
const start = names.indexOf("AA");

function bestPerMask(minutes) {
  const best = new Array(1 << useful.length).fill(-1);
  const dfs = (pos, left, mask, pressure) => {
    if (best[mask] < pressure) best[mask] = pressure;
    useful.forEach((v, bi) => {
      const t = left - d[pos][v] - 1;
      if (!(mask & (1 << bi)) && t > 0) dfs(v, t, mask | (1 << bi), pressure + t * flow[v]);
    });
  };
  dfs(start, minutes, 0, 0);
  return best;
}
console.log(Math.max(...bestPerMask(30)));
const b = [];
bestPerMask(26).forEach((p, m) => { if (p >= 0) b.push([m, p]); });
b.sort((x, y) => y[1] - x[1]);
let ans = 0;
for (let i = 0; i < b.length; i++) {
  if (b[i][1] * 2 < ans) break;
  for (let j = i + 1; j < b.length; j++) {
    if (b[i][1] + b[j][1] <= ans) break;
    if (!(b[i][0] & b[j][0])) ans = b[i][1] + b[j][1];
  }
}
console.log(ans);
