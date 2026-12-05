// Day 5: push seed intervals through each mapping stage, splitting intervals at mapping-range boundaries.
const fs = require("fs");
const blocks = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
const seeds = blocks[0].split(":")[1].trim().split(/\s+/).map(Number);
const maps = blocks.slice(1).map((b) => b.split("\n").slice(1).map((l) => l.split(" ").map(Number)));

function solve(intervals) {
  for (const m of maps) {
    const out = [];
    let todo = intervals;
    for (const [dst, src, n] of m) {
      const rest = [];
      for (const [lo, hi] of todo) {
        const a = Math.max(lo, src), b = Math.min(hi, src + n);
        if (a < b) out.push([a - src + dst, b - src + dst]);
        if (lo < Math.min(hi, src)) rest.push([lo, Math.min(hi, src)]);
        if (Math.max(lo, src + n) < hi) rest.push([Math.max(lo, src + n), hi]);
      }
      todo = rest;
    }
    intervals = out.concat(todo); // uncovered parts map to themselves
  }
  return Math.min(...intervals.map((x) => x[0]));
}

const s1 = seeds.map((s) => [s, s + 1]);
const s2 = [];
for (let i = 0; i < seeds.length; i += 2) s2.push([seeds[i], seeds[i] + seeds[i + 1]]);
console.log(solve(s1));
console.log(solve(s2));
