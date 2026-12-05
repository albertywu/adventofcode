// Cookies: enumerate every split of 100 teaspoons across the ingredients; part 2 requires exactly 500 calories.
const fs = require("fs");
const ings = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(l => l.trim())
  .map(l => l.match(/-?\d+/g).map(Number));
const n = ings.length;
let best1 = 0, best2 = 0;
function rec(i, left, tot) {
  if (i === n - 1) {
    const t = tot.map((v, k) => v + left * ings[i][k]);
    let score = 1;
    for (let k = 0; k < 4; k++) score *= Math.max(t[k], 0);
    best1 = Math.max(best1, score);
    if (t[4] === 500) best2 = Math.max(best2, score);
    return;
  }
  for (let a = 0; a <= left; a++) rec(i + 1, left - a, tot.map((v, k) => v + a * ings[i][k]));
}
rec(0, 100, [0, 0, 0, 0, 0]);
console.log(best1);
console.log(best2);
