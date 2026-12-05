// Walk the turns on a grid; part 2 records every visited block and stops at the first repeat.
const fs = require("fs");
const toks = fs.readFileSync(process.argv[2] || "input.txt", "utf8").replace(/,/g, " ").split(/\s+/).filter(Boolean);
let x = 0, y = 0, dx = 0, dy = 1, second = null;
const seen = new Set(["0,0"]);
for (const t of toks) {
  [dx, dy] = t[0] === "L" ? [-dy, dx] : [dy, -dx];
  for (let i = 0; i < parseInt(t.slice(1)); i++) {
    x += dx; y += dy;
    if (second === null) {
      if (seen.has(x + "," + y)) second = Math.abs(x) + Math.abs(y);
      seen.add(x + "," + y);
    }
  }
}
console.log(Math.abs(x) + Math.abs(y));
console.log(second);
