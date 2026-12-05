// Day 9: part 1 first number that is not a sum of two of the previous 25; part 2 contiguous run summing to it (sliding window).
const fs = require("fs");
const n = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean).map(Number);
const W = 25;
const ok = (i) => {
  const prev = n.slice(i - W, i);
  return prev.some((a) => a !== n[i] - a && prev.includes(n[i] - a));
};
let t = 0;
for (let i = W; i < n.length; i++) if (!ok(i)) { t = n[i]; break; }
console.log(t);
let lo = 0, s = 0;
for (let hi = 0; hi < n.length; hi++) {
  s += n[hi];
  while (s > t) s -= n[lo++];
  if (s === t && hi > lo) {
    const r = n.slice(lo, hi + 1);
    console.log(Math.min(...r) + Math.max(...r));
    break;
  }
}
