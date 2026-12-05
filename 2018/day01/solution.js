// Part 1: sum of changes. Part 2: loop the list, track seen running sums in a Set.
const fs = require("fs");
const nums = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean).map(Number);
console.log(nums.reduce((a, b) => a + b, 0));
const seen = new Set([0]);
let f = 0;
outer: for (;;) {
  for (const n of nums) {
    f += n;
    if (seen.has(f)) { console.log(f); break outer; }
    seen.add(f);
  }
}
