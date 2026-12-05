// Day 10: trace the loop from S; part 1 = loop length / 2; part 2 = shoelace area then Pick's theorem for interior tiles.
const fs = require("fs");
const g = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean);
const D = { N: [-1, 0], S: [1, 0], E: [0, 1], W: [0, -1] };
const OPP = { N: "S", S: "N", E: "W", W: "E" };
const P = { "|": "NS", "-": "EW", L: "NE", J: "NW", 7: "SW", F: "SE" };
let sr = 0, sc = 0;
g.forEach((row, r) => { if (row.includes("S")) { sr = r; sc = row.indexOf("S"); } });
let r = 0, c = 0, d = "";
for (d of "NESW") {
  r = sr + D[d][0]; c = sc + D[d][1];
  if (r >= 0 && r < g.length && c >= 0 && c < g[0].length && (P[g[r][c]] || "").includes(OPP[d])) break;
}
const pts = [[sr, sc]];
while (r !== sr || c !== sc) {
  pts.push([r, c]);
  d = [...P[g[r][c]]].find((x) => x !== OPP[d]);
  r += D[d][0]; c += D[d][1];
}
const n = pts.length;
let area2 = 0;
for (let i = 0; i < n; i++) {
  const [r1, c1] = pts[i], [r2, c2] = pts[(i + 1) % n];
  area2 += r1 * c2 - r2 * c1;
}
area2 = Math.abs(area2);
console.log(n / 2);
console.log(area2 / 2 - n / 2 + 1);
