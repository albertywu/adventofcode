// Day 14: ORE needed for n FUEL via demand propagation with leftovers; part 2 binary-searches n for 1e12 ORE.
const fs = require("fs");

const rx = new Map();
for (const line of fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n")) {
  const [lhs, rhs] = line.split(" => ");
  const [q, name] = rhs.split(" ");
  rx.set(name, [Number(q), lhs.split(", ").map((t) => { const [a, b] = t.split(" "); return [Number(a), b]; })]);
}

function oreFor(fuel) {
  const need = new Map([["FUEL", fuel]]);
  let ore = 0;
  const todo = ["FUEL"];
  while (todo.length) {
    const c = todo.pop(), n = need.get(c) || 0;
    if (n <= 0) continue;
    if (c === "ORE") { ore += n; need.set(c, 0); continue; }
    const [q, ins] = rx.get(c);
    const runs = Math.ceil(n / q);
    need.set(c, n - runs * q); // leftover stays as negative demand
    for (const [a, b] of ins) { need.set(b, (need.get(b) || 0) + a * runs); todo.push(b); }
  }
  return ore;
}

const LIMIT = 1e12;
console.log(oreFor(1));
let lo = 1, hi = 1;
while (oreFor(hi) <= LIMIT) hi *= 2;
while (lo < hi) {
  const mid = Math.floor((lo + hi + 1) / 2);
  if (oreFor(mid) <= LIMIT) lo = mid; else hi = mid - 1;
}
console.log(lo);
