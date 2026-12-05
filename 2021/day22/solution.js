// Signed cuboids: each new cuboid cancels its overlap with every existing one (inclusion-exclusion), then adds itself if "on".
const fs = require("fs");

function run(steps) {
  let cubes = []; // [sign, [x0, x1, y0, y1, z0, z1]] inclusive
  for (const [on, box] of steps) {
    const added = [];
    for (const [sign, c] of cubes) {
      const lo = [0, 2, 4].map((i) => Math.max(box[i], c[i]));
      const hi = [1, 3, 5].map((i) => Math.min(box[i], c[i]));
      if (lo[0] <= hi[0] && lo[1] <= hi[1] && lo[2] <= hi[2]) added.push([-sign, [lo[0], hi[0], lo[1], hi[1], lo[2], hi[2]]]);
    }
    if (on) added.push([1, box]);
    cubes = cubes.concat(added);
  }
  let total = 0;
  for (const [s, b] of cubes) total += s * (b[1] - b[0] + 1) * (b[3] - b[2] + 1) * (b[5] - b[4] + 1);
  return total;
}

const steps = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n")
  .map((l) => [l.startsWith("on"), l.match(/-?\d+/g).map(Number)]);
const init = [];
for (const [on, b] of steps) {
  const c = b.map((v, i) => (i % 2 === 0 ? Math.max(-50, v) : Math.min(50, v)));
  if (c[0] <= c[1] && c[2] <= c[3] && c[4] <= c[5]) init.push([on, c]);
}
console.log(run(init));
console.log(run(steps));
