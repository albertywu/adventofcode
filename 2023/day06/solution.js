// Day 6: count hold times h in [0,T] with h*(T-h) > D. Part 2 treats the rows as single concatenated numbers.
const fs = require("fs");
const [tl, dl] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n");
const ways = (t, d) => { let c = 0; for (let h = 0; h <= t; h++) if (h * (t - h) > d) c++; return c; };
const ts = tl.split(":")[1].trim().split(/\s+/), ds = dl.split(":")[1].trim().split(/\s+/);
let p1 = 1;
ts.forEach((t, i) => { p1 *= ways(+t, +ds[i]); });
console.log(p1);
console.log(ways(+ts.join(""), +ds.join("")));
