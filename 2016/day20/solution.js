// Sort and merge blocked ranges; first gap is part 1, total gap size is part 2.
const fs = require("fs");
const path = process.argv[2] || "input.txt";
const rs = fs.readFileSync(path, "utf8").trim().split(/\s+/).map((l) => l.split("-").map(Number));
rs.sort((a, b) => a[0] - b[0]);
let nxt = 0, allowed = 0, first = null;
for (const [lo, hi] of rs) {
  if (lo > nxt) {
    if (first === null) first = nxt;
    allowed += lo - nxt;
  }
  nxt = Math.max(nxt, hi + 1);
}
const MAX = 2 ** 32;
if (nxt < MAX) {
  if (first === null) first = nxt;
  allowed += MAX - nxt;
}
console.log(first);
console.log(allowed);
