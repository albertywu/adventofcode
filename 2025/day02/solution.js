// Brute force every ID in each range; check if the string is a block repeated twice (p1) or 2+ times (p2).
const fs = require("fs");
const path = process.argv[2] || "input.txt";
let p1 = 0, p2 = 0;
for (const r of fs.readFileSync(path, "utf8").trim().split(",")) {
  const [a, b] = r.split("-").map(Number);
  for (let n = a; n <= b; n++) {
    const s = String(n), L = s.length;
    if (L % 2 === 0 && s.slice(0, L / 2) === s.slice(L / 2)) p1 += n;
    for (let k = 1; k <= L / 2; k++) {
      if (L % k === 0 && s.slice(0, k).repeat(L / k) === s) { p2 += n; break; }
    }
  }
}
console.log(String(p1));
console.log(String(p2));
