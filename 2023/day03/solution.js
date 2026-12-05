// Day 3: scan numbers; a number is a part if any neighbour is a symbol. '*' touching exactly two numbers is a gear.
const fs = require("fs");
const g = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean);
const H = g.length, W = g[0].length;
const isDigit = (ch) => ch >= "0" && ch <= "9";
let p1 = 0;
const gears = new Map();
for (let r = 0; r < H; r++) {
  let c = 0;
  while (c < W) {
    if (!isDigit(g[r][c])) { c++; continue; }
    let e = c;
    while (e < W && isDigit(g[r][e])) e++;
    const n = +g[r].slice(c, e);
    let part = false;
    for (let rr = Math.max(0, r - 1); rr < Math.min(H, r + 2); rr++)
      for (let cc = Math.max(0, c - 1); cc < Math.min(W, e + 1); cc++) {
        const ch = g[rr][cc];
        if (!isDigit(ch) && ch !== ".") {
          part = true;
          if (ch === "*") {
            const k = rr * W + cc;
            if (!gears.has(k)) gears.set(k, []);
            gears.get(k).push(n);
          }
        }
      }
    if (part) p1 += n;
    c = e;
  }
}
let p2 = 0;
for (const v of gears.values()) if (v.length === 2) p2 += v[0] * v[1];
console.log(p1);
console.log(p2);
