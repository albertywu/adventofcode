// Run the dance once for part 1; for part 2 find the cycle length of the repeated dance and use 10^9 mod cycle.
const fs = require("fs");
const moves = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split(",");
const n = process.argv[3] ? Number(process.argv[3]) : 16;
const start = "abcdefghijklmnop".slice(0, n);

function dance(s) {
  let p = s.split("");
  for (const m of moves) {
    if (m[0] === "s") {
      const k = Number(m.slice(1)) % n;
      p = p.slice(n - k).concat(p.slice(0, n - k));
    } else if (m[0] === "x") {
      const [a, b] = m.slice(1).split("/").map(Number);
      [p[a], p[b]] = [p[b], p[a]];
    } else {
      const [a, b] = m.slice(1).split("/");
      const i = p.indexOf(a), j = p.indexOf(b);
      p[i] = b; p[j] = a;
    }
  }
  return p.join("");
}

const seen = [start];
let s = start;
for (;;) {
  s = dance(s);
  if (s === start) break;
  seen.push(s);
}
console.log(dance(start));
console.log(seen[1000000000 % seen.length]);
