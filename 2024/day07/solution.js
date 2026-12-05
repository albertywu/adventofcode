// Day 7: DFS over left-to-right operator choices (+, *, and || for part 2), pruning once the value exceeds the target.
const rows = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean).map(l => {
  const [t, n] = l.split(":");
  return [BigInt(t), n.trim().split(/\s+/).map(BigInt)];
});
function ok(t, n, i, cur, cat) {
  if (cur > t) return false;
  if (i === n.length) return cur === t;
  return ok(t, n, i + 1, cur + n[i], cat) || ok(t, n, i + 1, cur * n[i], cat) ||
    (cat && ok(t, n, i + 1, BigInt(cur.toString() + n[i].toString()), cat));
}
let p1 = 0n, p2 = 0n;
for (const [t, n] of rows) {
  if (ok(t, n, 1, n[0], false)) p1 += t;
  if (ok(t, n, 1, n[0], true)) p2 += t;
}
console.log(p1.toString()); console.log(p2.toString());
