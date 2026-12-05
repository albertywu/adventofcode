// Record first-visit step counts of wire 1 in a Map, walk wire 2 and look up crossings.
const fs = require("fs");
const lines = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n");
const D = { R: [1, 0], L: [-1, 0], U: [0, 1], D: [0, -1] };

function walk(path, visit) {
  let x = 0, y = 0, s = 0;
  for (const tok of path.split(",")) {
    const [dx, dy] = D[tok[0]];
    for (let i = 0; i < Number(tok.slice(1)); i++) {
      x += dx; y += dy; s++;
      visit(x, y, s);
    }
  }
}

const first = new Map();
walk(lines[0], (x, y, s) => { const k = x + "," + y; if (!first.has(k)) first.set(k, s); });
let best1 = Infinity, best2 = Infinity;
walk(lines[1], (x, y, s) => {
  const k = x + "," + y;
  if (first.has(k)) {
    best1 = Math.min(best1, Math.abs(x) + Math.abs(y));
    best2 = Math.min(best2, first.get(k) + s);
  }
});
console.log(best1);
console.log(best2);
