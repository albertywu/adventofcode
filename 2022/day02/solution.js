// Rock-paper-scissors as 0/1/2: outcome = (b-a+1)%3; part 2 reads the second column as the outcome instead.
const fs = require("fs");
const lines = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter((l) => l);
let p1 = 0, p2 = 0;
for (const line of lines) {
  const a = line.charCodeAt(0) - 65, b = line.charCodeAt(2) - 88;
  p1 += b + 1 + 3 * ((b - a + 4) % 3);
  p2 += ((a + b + 2) % 3) + 1 + 3 * b;
}
console.log(p1);
console.log(p2);
