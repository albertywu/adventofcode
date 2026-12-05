// Day 2: parse "lo-hi c: pw"; part 1 counts letter occurrences in range, part 2 XORs two positions.
const fs = require("fs");
let p1 = 0, p2 = 0;
for (const line of fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  if (!line.trim()) continue;
  const [rng, c, pw] = line.split(" ");
  const [lo, hi] = rng.split("-").map(Number);
  const ch = c[0];
  const cnt = [...pw].filter((x) => x === ch).length;
  if (cnt >= lo && cnt <= hi) p1++;
  if ((pw[lo - 1] === ch) !== (pw[hi - 1] === ch)) p2++;
}
console.log(p1);
console.log(p2);
