// Brute-force press time t: disc i (1-based) needs (start + t + i) % size == 0. Part 2 adds an 11-slot disc at 0.
const fs = require("fs");
const discs = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n").map((l) => {
  const m = l.match(/\d+/g).map(Number);
  return [m[1], m[3]];
});
const firstTime = (ds) => {
  let t = 0;
  while (!ds.every(([n, p], i) => (p + t + i + 1) % n === 0)) t++;
  return t;
};
console.log(firstTime(discs));
console.log(firstTime([...discs, [11, 0]]));
