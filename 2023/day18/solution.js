// Day 18: area of the dug loop = shoelace area + half the perimeter + 1 (Pick's theorem). Part 2 decodes steps from the hex colour.
const fs = require("fs");
function area(steps) {
  let x = 0n, y = 0n, twice = 0n, perim = 0n;
  for (const [dx, dy, n] of steps) {
    const nx = x + BigInt(dx) * n, ny = y + BigInt(dy) * n;
    twice += x * ny - nx * y;
    perim += n;
    x = nx; y = ny;
  }
  if (twice < 0n) twice = -twice;
  return twice / 2n + perim / 2n + 1n;
}
const D = { R: [1, 0], D: [0, 1], L: [-1, 0], U: [0, -1] };
const HEX = [[1, 0], [0, 1], [-1, 0], [0, -1]];
const s1 = [], s2 = [];
for (const line of fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n")) {
  const [d, n, colRaw] = line.split(" ");
  s1.push([...D[d], BigInt(n)]);
  const col = colRaw.replace(/[(#)]/g, "");
  s2.push([...HEX[Number(col[5])], BigInt(parseInt(col.slice(0, 5), 16))]);
}
console.log(String(area(s1)));
console.log(String(area(s2)));
