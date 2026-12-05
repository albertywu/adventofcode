// Day 5: boarding pass is a 10-bit binary number (B/R = 1); part 2 is the one missing id between min and max.
const fs = require("fs");
const ids = new Set(
  fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter((l) => l.trim())
    .map((l) => parseInt(l.trim().replace(/[BR]/g, "1").replace(/[FL]/g, "0"), 2)),
);
const mx = Math.max(...ids), mn = Math.min(...ids);
console.log(mx);
for (let i = mn; i < mx; i++) if (!ids.has(i)) { console.log(i); break; }
