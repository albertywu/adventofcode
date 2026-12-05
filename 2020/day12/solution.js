// Day 12: ferry navigation. Part 1 moves/turns the ship; part 2 moves a waypoint that the ship follows on F.
const fs = require("fs");
const cmds = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean).map((l) => [l[0], +l.slice(1)]);
const DIR = { N: [0, 1], S: [0, -1], E: [1, 0], W: [-1, 0] };
const rotate = (x, y, deg) => { // counter-clockwise, deg multiple of 90
  for (let i = 0; i < (((deg / 90) % 4) + 4) % 4; i++) [x, y] = [-y, x];
  return [x, y];
};
let x = 0, y = 0, h = [1, 0];
for (const [c, n] of cmds) {
  if (DIR[c]) { x += DIR[c][0] * n; y += DIR[c][1] * n; }
  else if (c === "L") h = rotate(...h, n);
  else if (c === "R") h = rotate(...h, -n);
  else { x += h[0] * n; y += h[1] * n; }
}
console.log(Math.abs(x) + Math.abs(y));
x = 0; y = 0;
let w = [10, 1];
for (const [c, n] of cmds) {
  if (DIR[c]) { w[0] += DIR[c][0] * n; w[1] += DIR[c][1] * n; }
  else if (c === "L") w = rotate(...w, n);
  else if (c === "R") w = rotate(...w, -n);
  else { x += w[0] * n; y += w[1] * n; }
}
console.log(Math.abs(x) + Math.abs(y));
