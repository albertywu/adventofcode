// Part 1: the root is the program nobody holds up. Part 2: walk down into the odd-weight subtree
// until its children are balanced; that node's weight must change by the difference of totals.
const lines = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter((l) => l.trim());
const weight = {}, kids = {};
for (const l of lines) {
  const names = l.match(/[a-z]+/g);
  weight[names[0]] = +l.match(/\d+/)[0];
  kids[names[0]] = names.slice(1);
}
const held = new Set(Object.values(kids).flat());
const root = Object.keys(weight).find((n) => !held.has(n));
const total = {};
const tot = (n) => (total[n] = weight[n] + kids[n].reduce((s, c) => s + tot(c), 0));
tot(root);
// Returns [commonTotal, oddChild] if n's children are unbalanced, else null.
function imbalance(n) {
  const counts = new Map();
  for (const c of kids[n]) counts.set(total[c], (counts.get(total[c]) || 0) + 1);
  if (counts.size < 2) return null;
  let good = null;
  for (const [t, k] of counts) if (k > 1) good = t;
  return [good, kids[n].find((c) => total[c] !== good)];
}
function solve(n) {
  let [want, node] = imbalance(n);
  for (;;) {
    const next = imbalance(node);
    if (!next) return weight[node] + want - total[node];
    [want, node] = next;
  }
}
console.log(root);
console.log(solve(root));
