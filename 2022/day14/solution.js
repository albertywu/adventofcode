// Day 14: simulate falling sand on a grid; part 1 stops when sand falls past the lowest rock, part 2 adds a floor.
const fs = require("fs");
const rocks = new Set();
let maxy = 0;
for (const line of fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  if (!line.trim()) continue;
  const pts = line.split("->").map(p => p.split(",").map(Number));
  for (let i = 0; i + 1 < pts.length; i++) {
    const [x1, y1] = pts[i], [x2, y2] = pts[i + 1];
    for (let x = Math.min(x1, x2); x <= Math.max(x1, x2); x++)
      for (let y = Math.min(y1, y2); y <= Math.max(y1, y2); y++) {
        rocks.add(x * 1000 + y);
        maxy = Math.max(maxy, y);
      }
  }
}
function simulate(floor) {
  const blocked = new Set(rocks);
  let count = 0;
  const path = [[500, 0]];
  while (path.length) {
    const [x, y] = path[path.length - 1];
    if (!floor && y > maxy) break;
    let moved = false;
    for (const nx of [x, x - 1, x + 1]) {
      const ny = y + 1;
      if (!blocked.has(nx * 1000 + ny) && !(floor && ny === maxy + 2)) {
        path.push([nx, ny]);
        moved = true;
        break;
      }
    }
    if (!moved) {
      blocked.add(x * 1000 + y);
      count++;
      path.pop();
    }
  }
  return count;
}
console.log(simulate(false));
console.log(simulate(true));
