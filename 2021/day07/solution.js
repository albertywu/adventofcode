// Try every target position; cost is |d| (part 1) or d(d+1)/2 (part 2). Brute force is fast enough.
const xs = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim().split(",").map(Number);
const lo = Math.min(...xs), hi = Math.max(...xs);
let best1 = Infinity, best2 = Infinity;
for (let p = lo; p <= hi; p++) {
  let c1 = 0, c2 = 0;
  for (const x of xs) {
    const d = Math.abs(x - p);
    c1 += d;
    c2 += (d * (d + 1)) / 2;
  }
  best1 = Math.min(best1, c1);
  best2 = Math.min(best2, c2);
}
console.log(best1);
console.log(best2);
