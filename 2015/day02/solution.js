// Day 2: per box (l,w,h): paper = surface + smallest face; ribbon = smallest face perimeter + volume.
const lines = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter((l) => l.trim());
let paper = 0, ribbon = 0;
for (const line of lines) {
  const [a, b, c] = line.trim().split("x").map(Number).sort((x, y) => x - y);
  paper += 2 * (a * b + b * c + a * c) + a * b;
  ribbon += 2 * (a + b) + a * b * c;
}
console.log(paper);
console.log(ribbon);
