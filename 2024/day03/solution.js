// Day 3: scan for mul(a,b)/do()/don't() with a regex; part 2 honours the enable flag.
const s = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8");
let p1 = 0, p2 = 0, on = true;
for (const m of s.matchAll(/mul\((\d{1,3}),(\d{1,3})\)|do\(\)|don't\(\)/g)) {
  if (m[0] === "do()") on = true;
  else if (m[0] === "don't()") on = false;
  else { const v = Number(m[1]) * Number(m[2]); p1 += v; if (on) p2 += v; }
}
console.log(p1); console.log(p2);
