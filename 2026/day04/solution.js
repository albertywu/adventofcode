// Day 4: smallest period p such that, within each residue class mod p, all non-'?' characters agree.
// Part 1 sums the period of every line; part 2 takes the period of all lines joined.
const fs = require("fs");

function period(s) {
  const n = s.length;
  for (let p = 1; p <= n; p++) {
    const seen = new Array(p).fill("");
    let ok = true;
    for (let i = 0; i < n && ok; i++) {
      if (s[i] === "?") continue;
      const k = i % p;
      if (seen[k] === "") seen[k] = s[i];
      else if (seen[k] !== s[i]) ok = false;
    }
    if (ok) return p;
  }
}

const text = fs.readFileSync(process.argv[2] || "input.txt", "utf8");
const lines = text.split("\n").map((l) => l.trim()).filter((l) => l);
console.log(lines.reduce((sum, l) => sum + period(l), 0));
console.log(period(text.split(/\s+/).join("")));
