// Part 1: sum values valid for no rule. Part 2: per-column candidate rules, resolved by repeated elimination.
const sec = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
const rules = sec[0].split("\n").map((l) => {
  const [name, rest] = l.split(": ");
  const [a, b, c, d] = rest.match(/\d+/g).map(Number);
  return { name, a, b, c, d };
});
const ok = (r, v) => (r.a <= v && v <= r.b) || (r.c <= v && v <= r.d);
const mine = sec[1].split("\n")[1].split(",").map(Number);
const near = sec[2].split("\n").slice(1).map((l) => l.split(",").map(Number));
let err = 0;
const valid = [];
for (const t of near) {
  const bad = t.filter((v) => !rules.some((r) => ok(r, v)));
  err += bad.reduce((x, y) => x + y, 0);
  if (!bad.length) valid.push(t);
}
console.log(String(err));
const n = rules.length;
const cand = [];
for (let c = 0; c < n; c++) {
  cand.push(new Set(rules.map((_, i) => i).filter((i) => valid.every((t) => ok(rules[i], t[c])))));
}
const assign = new Map();
while (assign.size < n) {
  let c = 0;
  while (assign.has(c) || cand[c].size !== 1) c++;
  const r = [...cand[c]][0];
  assign.set(c, r);
  for (let o = 0; o < n; o++) if (o !== c) cand[o].delete(r);
}
let prod = 1;
for (const [c, r] of assign) if (rules[r].name.startsWith("departure")) prod *= mine[c];
console.log(String(prod));
