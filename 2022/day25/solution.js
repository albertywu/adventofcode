// Day 25: convert SNAFU (balanced base 5, digits = - 0 1 2) to ints, sum, and convert the total back. Part 2 is the free star.
const fs = require("fs");
const DIG = { "=": -2n, "-": -1n, "0": 0n, "1": 1n, "2": 2n };
const fromSnafu = s => [...s].reduce((n, ch) => n * 5n + DIG[ch], 0n);
const toSnafu = n => {
  let out = "";
  while (n > 0n) {
    out = "=-012"[Number((n + 2n) % 5n)] + out;
    n = (n + 2n) / 5n;
  }
  return out || "0";
};
let total = 0n;
for (const l of fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) if (l.trim()) total += fromSnafu(l.trim());
console.log(toSnafu(total));
console.log("*");
