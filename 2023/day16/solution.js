// Day 16: trace light through mirrors/splitters with an explicit stack over (row, col, dir) states; part 2 tries every edge entry.
const fs = require("fs");
const grid = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n");
const H = grid.length, W = grid[0].length;
const DR = [-1, 0, 1, 0], DC = [0, 1, 0, -1]; // up right down left
const SLASH = [1, 0, 3, 2], BACK = [3, 2, 1, 0];
function energized(r0, c0, d0) {
  const seen = new Uint8Array(H * W * 4);
  const cells = new Uint8Array(H * W);
  let count = 0;
  const stack = [[r0, c0, d0]];
  while (stack.length) {
    const [r, c, d] = stack.pop();
    if (r < 0 || r >= H || c < 0 || c >= W) continue;
    const k = (r * W + c) * 4 + d;
    if (seen[k]) continue;
    seen[k] = 1;
    if (!cells[r * W + c]) { cells[r * W + c] = 1; count++; }
    const ch = grid[r][c];
    let dirs;
    if (ch === "/") dirs = [SLASH[d]];
    else if (ch === "\\") dirs = [BACK[d]];
    else if (ch === "|" && d % 2 === 1) dirs = [0, 2];
    else if (ch === "-" && d % 2 === 0) dirs = [1, 3];
    else dirs = [d];
    for (const nd of dirs) stack.push([r + DR[nd], c + DC[nd], nd]);
  }
  return count;
}
console.log(energized(0, 0, 1));
let best = 0;
for (let i = 0; i < H; i++) best = Math.max(best, energized(i, 0, 1), energized(i, W - 1, 3));
for (let j = 0; j < W; j++) best = Math.max(best, energized(0, j, 2), energized(H - 1, j, 0));
console.log(best);
