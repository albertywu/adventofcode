// Union-find over points with Manhattan distance <= 3; answer is the number of components. Part 2: free star.
const fs = require("fs");
const pts = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(l => l.trim())
  .map(l => l.split(",").map(Number));
const parent = pts.map((_, i) => i);
const find = a => { while (parent[a] !== a) { parent[a] = parent[parent[a]]; a = parent[a]; } return a; };
for (let i = 0; i < pts.length; i++)
  for (let j = 0; j < i; j++) {
    let d = 0;
    for (let k = 0; k < 4; k++) d += Math.abs(pts[i][k] - pts[j][k]);
    if (d <= 3) parent[find(i)] = find(j);
  }
console.log(pts.filter((_, i) => find(i) === i).length);
console.log("*");
