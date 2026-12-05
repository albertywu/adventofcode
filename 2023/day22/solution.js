// Day 22: drop bricks in z order onto a height map, record who supports whom. Part 1: bricks nobody depends on solely; part 2: chain-reaction size per brick.
const fs = require("fs");
const bricks = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n").map(line => {
  const [x1, y1, z1, x2, y2, z2] = line.split(/[,~]/).map(Number);
  return [Math.min(z1, z2), Math.max(z1, z2), Math.min(x1, x2), Math.max(x1, x2), Math.min(y1, y2), Math.max(y1, y2)];
});
bricks.sort((a, b) => a[0] - b[0]);
const top = new Map(); // "x,y" -> [height, brick]
const below = bricks.map(() => new Set()), above = bricks.map(() => new Set());
bricks.forEach(([z1, z2, xa, xb, ya, yb], i) => {
  const cells = [];
  for (let x = xa; x <= xb; x++) for (let y = ya; y <= yb; y++) cells.push(x + "," + y);
  const get = c => top.get(c) || [0, -1];
  const rest = Math.max(...cells.map(c => get(c)[0]));
  for (const c of cells) {
    const [h, j] = get(c);
    if (h === rest && j >= 0) { below[i].add(j); above[j].add(i); }
    top.set(c, [rest + z2 - z1 + 1, i]);
  }
});
let p1 = 0;
for (let i = 0; i < bricks.length; i++) if ([...above[i]].every(j => below[j].size > 1)) p1++;
console.log(p1);
let total = 0;
for (let i = 0; i < bricks.length; i++) {
  const fallen = new Set([i]), queue = [i];
  while (queue.length) {
    const cur = queue.pop();
    for (const j of above[cur]) {
      if (!fallen.has(j) && [...below[j]].every(b => fallen.has(b))) { fallen.add(j); queue.push(j); }
    }
  }
  total += fallen.size - 1;
}
console.log(total);
