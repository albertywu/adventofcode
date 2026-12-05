// Sum calories per elf (blank-line separated groups); part 1 max, part 2 top-3 sum.
const fs = require("fs");
const path = process.argv[2] || "input.txt";
const groups = fs.readFileSync(path, "utf8").trim().split("\n\n");
const totals = groups
  .map((g) => g.split(/\s+/).reduce((a, x) => a + Number(x), 0))
  .sort((a, b) => b - a);
console.log(totals[0]);
console.log(totals[0] + totals[1] + totals[2]);
