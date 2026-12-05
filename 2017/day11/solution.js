// Hex grid with axial coords; distance = (|q|+|r|+|q+r|)/2. p1 = final distance, p2 = max distance along the path.
const fs = require("fs");
const D = { n: [0, -1], s: [0, 1], ne: [1, -1], sw: [-1, 1], nw: [-1, 0], se: [1, 0] };
let q = 0, r = 0, best = 0;
const dist = () => (Math.abs(q) + Math.abs(r) + Math.abs(q + r)) / 2;
for (const step of fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split(",")) {
  const [dq, dr] = D[step.trim()];
  q += dq; r += dr;
  best = Math.max(best, dist());
}
console.log(dist());
console.log(best);
