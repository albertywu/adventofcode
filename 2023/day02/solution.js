// Day 2: per game take the max of each colour seen; part 1 checks against 12/13/14, part 2 sums the products.
const fs = require("fs");
const lim = { red: 12, green: 13, blue: 14 };
let p1 = 0, p2 = 0;
for (const line of fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  if (!line) continue;
  const t = line.replace(/[:;,]/g, " ").split(/\s+/).filter(Boolean);
  const mx = { red: 0, green: 0, blue: 0 };
  for (let i = 2; i < t.length; i += 2) mx[t[i + 1]] = Math.max(mx[t[i + 1]], +t[i]);
  if (Object.keys(lim).every((c) => mx[c] <= lim[c])) p1 += +t[1];
  p2 += mx.red * mx.green * mx.blue;
}
console.log(p1);
console.log(p2);
