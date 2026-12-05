// Day 1: find 2 / 3 entries summing to 2020 and multiply them (set lookup).
const fs = require("fs");
const nums = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean).map(Number);
const s = new Set(nums);
let p1 = 0, p2 = 0;
for (const a of nums) if (!p1 && s.has(2020 - a)) p1 = a * (2020 - a);
for (const a of nums) for (const b of nums) if (!p2 && s.has(2020 - a - b)) p2 = a * b * (2020 - a - b);
console.log(p1);
console.log(p2);
