// Layer d with range r catches a packet delayed by t iff (t+d) % (2*(r-1)) == 0.
const fs = require("fs");
const file = process.argv[2] || "input.txt";
const layers = fs.readFileSync(file, "utf8").split("\n").filter(l => l.trim())
  .map(l => l.replace(":", " ").trim().split(/\s+/).map(Number));
const period = r => Math.max(1, 2 * (r - 1));
let p1 = 0;
for (const [d, r] of layers) if (d % period(r) === 0) p1 += d * r;
let t = 0;
while (layers.some(([d, r]) => (t + d) % period(r) === 0)) t++;
console.log(p1);
console.log(t);
