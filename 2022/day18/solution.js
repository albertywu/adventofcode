// Day 18: part 1 counts cube faces not touching another cube; part 2 flood-fills the surrounding air and counts only
// faces touching that outside air.
const fs = require("fs");
const cubes = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(l => l.trim()).map(l => l.split(",").map(Number));
const key = p => p[0] + "," + p[1] + "," + p[2];
const set = new Set(cubes.map(key));
const DIRS = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];
const add = (p, d) => [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
let p1 = 0;
for (const c of cubes) for (const d of DIRS) if (!set.has(key(add(c, d)))) p1++;
console.log(p1);

const lo = Math.min(...cubes.flat()) - 1, hi = Math.max(...cubes.flat()) + 1;
const start = [lo, lo, lo];
const air = new Set([key(start)]);
const q = [start];
for (let h = 0; h < q.length; h++) {
  for (const d of DIRS) {
    const n = add(q[h], d);
    if (n.every(v => v >= lo && v <= hi) && !set.has(key(n)) && !air.has(key(n))) { air.add(key(n)); q.push(n); }
  }
}
let p2 = 0;
for (const c of cubes) for (const d of DIRS) if (air.has(key(add(c, d)))) p2++;
console.log(p2);
