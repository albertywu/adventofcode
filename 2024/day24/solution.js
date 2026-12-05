// Simulate gates by memoised evaluation. Part 2: find wires violating ripple-carry adder rules.
const fs = require("fs");
const [top, bot] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
const vals = new Map();
for (const l of top.split("\n")) { const [k, v] = l.split(": "); vals.set(k, BigInt(v)); }
const gates = bot.split("\n").map((l) => { const [a, op, b, , c] = l.split(" "); return { a, op, b, c }; });
const byOut = new Map(gates.map((g) => [g.c, g]));
function ev(w) {
  if (!vals.has(w)) {
    const g = byOut.get(w), x = ev(g.a), y = ev(g.b);
    vals.set(w, g.op === "AND" ? x & y : g.op === "OR" ? x | y : x ^ y);
  }
  return vals.get(w);
}
const zs = [...byOut.keys()].filter((w) => w[0] === "z").sort();
let r = 0n;
for (const z of zs) r |= ev(z) << BigInt(parseInt(z.slice(1)));
console.log(r.toString());
const last = zs[zs.length - 1];
const xy = (w) => w[0] === "x" || w[0] === "y";
const first = (a, b) => (a === "x00" && b === "y00") || (a === "y00" && b === "x00");
const bad = new Set();
for (const { a, op, b, c } of gates) {
  const users = gates.filter((g) => g.a === c || g.b === c).map((g) => g.op);
  if (c[0] === "z" && c !== last && op !== "XOR") bad.add(c);
  if (op === "XOR" && !xy(a) && c[0] !== "z") bad.add(c);
  if (op === "XOR" && xy(a) && !first(a, b) && !users.includes("XOR")) bad.add(c);
  if (op === "AND" && !first(a, b) && !users.includes("OR")) bad.add(c);
}
if (byOut.get(last).op !== "OR") bad.add(last);
console.log([...bad].sort().join(","));
