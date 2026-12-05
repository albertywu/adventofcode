// Pairs "a-b,c-d": p1 counts fully-contained ranges, p2 counts any overlap.
const fs = require("fs");
const lines = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter((l) => l);
let p1 = 0, p2 = 0;
for (const line of lines) {
  const [a, b, c, d] = line.match(/\d+/g).map(Number);
  if ((a <= c && d <= b) || (c <= a && b <= d)) p1++;
  if (a <= d && c <= b) p2++;
}
console.log(p1);
console.log(p2);
