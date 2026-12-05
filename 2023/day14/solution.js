// Day 14: roll rocks north and sum load; part 2 runs 1e9 spin cycles using cycle detection on the grid state.
const fs = require("fs");
function tiltNorth(g) {
  const h = g.length, w = g[0].length;
  g = g.map(r => r.split(""));
  for (let c = 0; c < w; c++) {
    let free = 0;
    for (let r = 0; r < h; r++) {
      if (g[r][c] === "#") free = r + 1;
      else if (g[r][c] === "O") { g[r][c] = "."; g[free][c] = "O"; free++; }
    }
  }
  return g.map(r => r.join(""));
}
function rotateCw(g) {
  const out = [];
  for (let c = 0; c < g[0].length; c++) {
    let s = "";
    for (let r = g.length - 1; r >= 0; r--) s += g[r][c];
    out.push(s);
  }
  return out;
}
function spin(g) {
  for (let i = 0; i < 4; i++) g = rotateCw(tiltNorth(g));
  return g;
}
function load(g) {
  let s = 0;
  g.forEach((r, i) => { for (const ch of r) if (ch === "O") s += g.length - i; });
  return s;
}
const grid = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n");
console.log(load(tiltNorth(grid)));
const total = 1000000000;
let seen = new Map(), g = grid, i = 0;
while (i < total) {
  const key = g.join("\n");
  if (seen.has(key)) {
    const len = i - seen.get(key);
    i += Math.floor((total - i) / len) * len;
    seen = new Map();
    if (i >= total) break;
  }
  seen.set(key, i);
  g = spin(g); i++;
}
console.log(load(g));
