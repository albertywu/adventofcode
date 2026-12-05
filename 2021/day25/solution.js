// Simulate: all east-facing move simultaneously (with wrap), then all south-facing; stop at the first step with no move.
const fs = require("fs");
const grid = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n").map((l) => [...l]);
const h = grid.length, w = grid[0].length;
let steps = 0;
for (;;) {
  steps++;
  let moved = false;
  for (const [ch, dy, dx] of [[">", 0, 1], ["v", 1, 0]]) {
    const movers = [];
    for (let y = 0; y < h; y++)
      for (let x = 0; x < w; x++)
        if (grid[y][x] === ch && grid[(y + dy) % h][(x + dx) % w] === ".") movers.push([y, x]);
    for (const [y, x] of movers) {
      grid[y][x] = ".";
      grid[(y + dy) % h][(x + dx) % w] = ch;
    }
    if (movers.length) moved = true;
  }
  if (!moved) break;
}
console.log(steps);
console.log("*");
