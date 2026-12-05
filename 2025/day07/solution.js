// Row-by-row beam simulation with timeline counts per column: splits counted for p1, total timelines for p2.
const fs = require("fs");
const rows = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean);
const W = rows[0].length;
let beams = new Array(W).fill(0n);
beams[rows[0].indexOf("S")] = 1n;
let splits = 0;
for (const row of rows.slice(1)) {
  const nxt = new Array(W).fill(0n);
  for (let x = 0; x < W; x++) {
    const c = beams[x];
    if (c === 0n) continue;
    if (row[x] === "^") {
      splits++;
      if (x > 0) nxt[x - 1] += c;
      if (x < W - 1) nxt[x + 1] += c;
    } else nxt[x] += c;
  }
  beams = nxt;
}
console.log(splits);
console.log(String(beams.reduce((a, b) => a + b, 0n)));
