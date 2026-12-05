// Day 3: count squares (axis-aligned; then any rotation) whose four corners are all trees.
// Every square has one edge vector (a, b), a > 0, b >= 0; corners p, p+(a,b), p+(a-b,a+b), p+(-b,a).
const fs = require("fs");
const grid = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter((l) => l);
const H = grid.length, W = grid[0].length;
const tree = grid.map((r) => Uint8Array.from(r, (ch) => (ch === "#" ? 1 : 0)));
const at = (x, y) => x >= 0 && x < W && tree[y][x] === 1;

function count(axisOnly) {
  let n = 0;
  for (let a = 1; a < H; a++)
    for (let b = 0; b < (axisOnly ? 1 : H - a); b++)
      for (let y = 0; y < H - a - b; y++)
        for (let x = 0; x < W; x++)
          if (tree[y][x] && at(x + a, y + b) && at(x + a - b, y + a + b) && at(x - b, y + a)) n++;
  return n;
}

console.log(count(true));
console.log(count(false));
