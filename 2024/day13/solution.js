// Each machine is a 2x2 linear system solved with Cramer's rule (BigInt); keep non-negative integer solutions.
const fs = require("fs");
const path = process.argv[2] || "input.txt";
const machines = fs.readFileSync(path, "utf8").trim().split("\n\n")
  .map(b => b.match(/\d+/g).map(BigInt));

function cost(ax, ay, bx, by, px, py, limit) {
  const det = ax * by - ay * bx;
  if (det === 0n) return 0n;
  const n1 = px * by - py * bx, n2 = ax * py - ay * px;
  if (n1 % det !== 0n || n2 % det !== 0n) return 0n;
  const na = n1 / det, nb = n2 / det;
  if (na < 0n || nb < 0n) return 0n;
  if (limit && (na > limit || nb > limit)) return 0n;
  return 3n * na + nb;
}

const OFF = 10n ** 13n;
let p1 = 0n, p2 = 0n;
for (const [ax, ay, bx, by, px, py] of machines) {
  p1 += cost(ax, ay, bx, by, px, py, 100n);
  p2 += cost(ax, ay, bx, by, px + OFF, py + OFF, 0n);
}
console.log(p1.toString());
console.log(p2.toString());
