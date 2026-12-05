// Split the worksheet into problems at all-space columns; p1 reads numbers by row, p2 by column.
const fs = require("fs");
let lines = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n");
while (lines.length && !lines[lines.length - 1].trim()) lines.pop();
const W = Math.max(...lines.map((l) => l.length));
lines = lines.map((l) => l.padEnd(W));
const R = lines.length - 1; // number rows; last row holds operators
const blocks = [];
let start = -1;
for (let x = 0; x <= W; x++) {
  const blank = x === W || lines.every((l) => l[x] === " ");
  if (!blank && start < 0) start = x;
  if (blank && start >= 0) { blocks.push([start, x]); start = -1; }
}
const apply = (op, nums) => nums.reduce((a, b) => (op === "+" ? a + b : a * b), op === "+" ? 0n : 1n);
let p1 = 0n, p2 = 0n;
for (const [s, e] of blocks) {
  const op = lines[R][s];
  const rows = [];
  for (let r = 0; r < R; r++) rows.push(BigInt(lines[r].slice(s, e).trim()));
  p1 += apply(op, rows);
  const cols = [];
  for (let x = s; x < e; x++) {
    let t = "";
    for (let r = 0; r < R; r++) t += lines[r][x];
    cols.push(BigInt(t.trim()));
  }
  p2 += apply(op, cols);
}
console.log(String(p1));
console.log(String(p2));
