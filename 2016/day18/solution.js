// The four trap rules reduce to: new tile is a trap iff left != right. Count safe tiles over N rows.
const fs = require("fs");

function safeTiles(first, rows) {
  const w = first.length;
  let row = Uint8Array.from(first, (c) => (c === "^" ? 1 : 0));
  let next = new Uint8Array(w);
  let safe = 0;
  for (let r = 0; r < rows; r++) {
    for (let i = 0; i < w; i++) {
      safe += 1 - row[i];
      next[i] = (i > 0 ? row[i - 1] : 0) ^ (i < w - 1 ? row[i + 1] : 0);
    }
    [row, next] = [next, row];
  }
  return safe;
}

const first = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim();
console.log(safeTiles(first, 40));
console.log(safeTiles(first, 400000));
