// Part 1: BFS after the first 1024 bytes fall. Part 2: binary search for the first byte that cuts off the exit.
const fs = require("fs");
const bytes = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(l => l.trim()).map(l => l.split(",").map(Number));
const [N, K] = bytes.length < 100 ? [7, 12] : [71, 1024];

function steps(k) {
  const blocked = new Set(bytes.slice(0, k).map(([x, y]) => y * N + x));
  const seen = new Set([0]);
  let frontier = [[0, 0]], d = 0;
  while (frontier.length) {
    const next = [];
    for (const [x, y] of frontier) {
      if (x === N - 1 && y === N - 1) return d;
      for (const [nx, ny] of [[x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1]]) {
        const key = ny * N + nx;
        if (nx >= 0 && nx < N && ny >= 0 && ny < N && !blocked.has(key) && !seen.has(key)) {
          seen.add(key); next.push([nx, ny]);
        }
      }
    }
    frontier = next; d++;
  }
  return null;
}

console.log(steps(K));
let lo = 0, hi = bytes.length; // steps(lo) reachable, steps(hi) unreachable
while (hi - lo > 1) {
  const mid = (lo + hi) >> 1;
  if (steps(mid) === null) hi = mid; else lo = mid;
}
console.log(bytes[hi - 1].join(","));
