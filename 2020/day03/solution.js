// Day 3: count trees hit on a horizontally repeating grid for each slope (right, down).
const fs = require("fs");
const g = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean);
const trees = (dx, dy) => {
  let n = 0;
  for (let y = 0; y < g.length; y += dy) if (g[y][((y / dy) * dx) % g[0].length] === "#") n++;
  return n;
};
console.log(trees(3, 1));
let p = 1;
for (const [dx, dy] of [[1, 1], [3, 1], [5, 1], [7, 1], [1, 2]]) p *= trees(dx, dy);
console.log(p);
