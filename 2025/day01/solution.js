// Simulate the dial mod 100; part 1 counts rests at 0, part 2 counts every click that hits 0.
const fs = require("fs");
const path = process.argv[2] || "input.txt";
let pos = 50, p1 = 0, p2 = 0;
for (const line of fs.readFileSync(path, "utf8").split(/\s+/).filter(Boolean)) {
  const n = parseInt(line.slice(1));
  const right = line[0] === "R";
  let first = right ? (100 - pos) % 100 : pos;
  if (first === 0) first = 100;
  if (n >= first) p2 += 1 + Math.floor((n - first) / 100);
  pos = (((pos + (right ? n : -n)) % 100) + 100) % 100;
  if (pos === 0) p1++;
}
console.log(p1);
console.log(p2);
