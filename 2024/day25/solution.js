// Count lock/key pairs whose column heights sum to at most 5 in every column. Part 2 is the free star.
const fs = require("fs");
const locks = [], keys = [];
for (const block of fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n")) {
  const rows = block.split("\n");
  const h = [...rows[0]].map((_, c) => rows.filter((r) => r[c] === "#").length - 1);
  (rows[0][0] === "#" ? locks : keys).push(h);
}
let n = 0;
for (const l of locks) for (const k of keys) if (l.every((a, i) => a + k[i] <= 5)) n++;
console.log(n);
console.log("*");
