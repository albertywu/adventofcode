// Redistribute the fullest bank (first on ties) until a configuration repeats.
// Part 1: steps until the first repeat; part 2: length of the cycle.
const b = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim().split(/\s+/).map(Number);
const seen = new Map();
let step = 0;
while (!seen.has(b.join(","))) {
  seen.set(b.join(","), step);
  const i = b.indexOf(Math.max(...b));
  const n = b[i];
  b[i] = 0;
  for (let k = 1; k <= n; k++) b[(i + k) % b.length]++;
  step++;
}
console.log(step);
console.log(step - seen.get(b.join(",")));
