// Day 7: key = (hand type from sorted card counts, card ranks). Part 2: J is a weak joker added to the biggest group.
const fs = require("fs");
const rows = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean).map((l) => l.split(" "));
function key(h, order, joker) {
  const c = {};
  for (const x of h) c[x] = (c[x] || 0) + 1;
  let j = 0;
  if (joker) { j = c.J || 0; delete c.J; }
  const counts = Object.values(c).sort((a, b) => b - a);
  if (!counts.length) counts.push(0);
  counts[0] += j;
  return [counts, [...h].map((x) => order.indexOf(x))];
}
function cmp(a, b) {
  for (let i = 0; i < Math.max(a[0].length, b[0].length); i++) {
    const d = (a[0][i] ?? -1) - (b[0][i] ?? -1);
    if (d) return d;
  }
  for (let i = 0; i < a[1].length; i++) if (a[1][i] !== b[1][i]) return a[1][i] - b[1][i];
  return 0;
}
function score(order, joker) {
  const ranked = rows.map((r) => [key(r[0], order, joker), +r[1]]).sort((x, y) => cmp(x[0], y[0]));
  return ranked.reduce((s, r, i) => s + (i + 1) * r[1], 0);
}
console.log(score("23456789TJQKA", false));
console.log(score("J23456789TQKA", true));
