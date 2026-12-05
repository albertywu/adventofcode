// Brute force the bounding box: nearest-point ownership (border owners are infinite) and total-distance region.
const fs = require("fs");
const pts = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean)
  .map((l) => l.split(",").map(Number));
const limit = pts.length > 10 ? 10000 : 32; // the puzzle example uses 32
const x0 = Math.min(...pts.map((p) => p[0])), x1 = Math.max(...pts.map((p) => p[0]));
const y0 = Math.min(...pts.map((p) => p[1])), y1 = Math.max(...pts.map((p) => p[1]));
const area = new Array(pts.length).fill(0);
const infinite = new Set();
let region = 0;
const margin = Math.floor(limit / pts.length) + 1;
for (let y = y0 - margin; y <= y1 + margin; y++) {
  for (let x = x0 - margin; x <= x1 + margin; x++) {
    let sum = 0, min = Infinity, cnt = 0, owner = -1;
    for (let i = 0; i < pts.length; i++) {
      const d = Math.abs(x - pts[i][0]) + Math.abs(y - pts[i][1]);
      sum += d;
      if (d < min) { min = d; cnt = 1; owner = i; } else if (d === min) cnt++;
    }
    if (sum < limit) region++;
    if (x >= x0 && x <= x1 && y >= y0 && y <= y1 && cnt === 1) {
      area[owner]++;
      if (x === x0 || x === x1 || y === y0 || y === y1) infinite.add(owner);
    }
  }
}
console.log(Math.max(...area.filter((_, i) => !infinite.has(i))));
console.log(region);
