// Reindeer race: closed-form distance for part 1; part 2 simulates second by second awarding leaders a point.
const fs = require("fs");
const T = 2503;
const deer = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(l => l.trim())
  .map(l => l.match(/\d+/g).map(Number));
const dist = ([speed, fly, rest], t) => {
  const full = Math.floor(t / (fly + rest)), rem = t % (fly + rest);
  return speed * (full * fly + Math.min(rem, fly));
};
console.log(Math.max(...deer.map(d => dist(d, T))));
const pts = new Array(deer.length).fill(0);
for (let t = 1; t <= T; t++) {
  const ds = deer.map(d => dist(d, t));
  const lead = Math.max(...ds);
  ds.forEach((x, i) => { if (x === lead) pts[i]++; });
}
console.log(Math.max(...pts));
