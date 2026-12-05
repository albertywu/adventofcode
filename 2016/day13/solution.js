// BFS over the implicit maze; part 1 = steps to (31,39), part 2 = cells reachable within 50 steps.
const fs = require("fs");
const fav = parseInt(fs.readFileSync(process.argv[2] || "input.txt", "utf8"));
const popcount = (n) => { let c = 0; while (n) { c += n & 1; n >>>= 1; } return c; };
const isOpen = (x, y) => popcount(x*x + 3*x + 2*x*y + y + y*y + fav) % 2 === 0;
const dist = new Map([["1,1", 0]]);
const q = [[1, 1]];
for (let i = 0; i < q.length; i++) {
  const [x, y] = q[i];
  const d = dist.get(`${x},${y}`);
  for (const [nx, ny] of [[x+1, y], [x-1, y], [x, y+1], [x, y-1]]) {
    const k = `${nx},${ny}`;
    if (nx >= 0 && ny >= 0 && !dist.has(k) && isOpen(nx, ny)) {
      dist.set(k, d + 1);
      if (d + 1 < 200) q.push([nx, ny]);
    }
  }
}
console.log(dist.get("31,39"));
console.log([...dist.values()].filter((d) => d <= 50).length);
