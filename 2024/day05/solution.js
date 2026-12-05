// Day 5: rules a|b as a set; an update is valid if sorting by the rules keeps it unchanged. Part 2 sums middles of re-sorted bad ones.
const [rules, ups] = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
const R = new Set(rules.split("\n"));
const cmp = (a, b) => R.has(a + "|" + b) ? -1 : R.has(b + "|" + a) ? 1 : 0;
let p1 = 0, p2 = 0;
for (const l of ups.split("\n")) {
  const u = l.split(",");
  const s = [...u].sort(cmp);
  if (s.every((x, i) => x === u[i])) p1 += Number(u[u.length >> 1]);
  else p2 += Number(s[s.length >> 1]);
}
console.log(p1); console.log(p2);
