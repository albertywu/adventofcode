// Day 8: follow L/R instructions through a node graph. Part 2: each ghost's cycle length to a Z node; answer = LCM.
const fs = require("fs");
const [ins, rest] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
const g = {};
for (const l of rest.split("\n")) {
  const [a, b] = l.split(" = ");
  g[a] = b.replace(/[()]/g, "").split(", ");
}
function steps(node, done) {
  let n = 0;
  while (!done(node)) { node = g[node][ins[n % ins.length] === "L" ? 0 : 1]; n++; }
  return n;
}
const gcd = (a, b) => (b ? gcd(b, a % b) : a);
console.log("AAA" in g ? steps("AAA", (x) => x === "ZZZ") : 0);
let l = 1n;
for (const s of Object.keys(g).filter((k) => k.endsWith("A"))) {
  const n = BigInt(steps(s, (x) => x.endsWith("Z")));
  const d = BigInt(gcd(Number(l % n), Number(n)));
  l = (l / d) * n;
}
console.log(String(l));
