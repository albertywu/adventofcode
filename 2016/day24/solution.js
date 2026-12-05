// BFS from each numbered location for pairwise distances, then bitmask DP (TSP) for path and return-trip.
const fs = require("fs");
const path = process.argv[2] || "input.txt";
const grid = fs.readFileSync(path, "utf8").trim().split("\n");
const H = grid.length, W = grid[0].length;
const pts = [];
for (let y = 0; y < H; y++)
  for (let x = 0; x < W; x++) if (/\d/.test(grid[y][x])) pts[+grid[y][x]] = [x, y];
const n = pts.length;

function bfs([sx, sy]) {
  const dist = new Int32Array(W * H).fill(-1);
  dist[sy * W + sx] = 0;
  const q = [[sx, sy]];
  for (let i = 0; i < q.length; i++) {
    const [x, y] = q[i];
    for (const [nx, ny] of [[x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1]]) {
      if (grid[ny][nx] !== "#" && dist[ny * W + nx] < 0) {
        dist[ny * W + nx] = dist[y * W + x] + 1;
        q.push([nx, ny]);
      }
    }
  }
  return dist;
}

const d = pts.map((p) => { const dist = bfs(p); return pts.map(([x, y]) => dist[y * W + x]); });
const full = (1 << n) - 1;
const dp = Array.from({ length: 1 << n }, () => new Array(n).fill(Infinity));
dp[1][0] = 0;
for (let mask = 0; mask <= full; mask++)
  for (let last = 0; last < n; last++) {
    const cur = dp[mask][last];
    if (cur === Infinity) continue;
    for (let nxt = 0; nxt < n; nxt++)
      if (!((mask >> nxt) & 1)) {
        const m2 = mask | (1 << nxt);
        dp[m2][nxt] = Math.min(dp[m2][nxt], cur + d[last][nxt]);
      }
  }
console.log(Math.min(...dp[full]));
console.log(Math.min(...dp[full].map((v, i) => v + d[i][0])));
