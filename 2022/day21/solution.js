// Day 21: evaluate the monkey expression tree; for part 2 find the branch of root that depends on "humn" and invert
// each operation on the way down to solve for humn.
const fs = require("fs");
const monkeys = new Map();
for (const line of fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  if (!line.trim()) continue;
  const [name, expr] = line.trim().split(": ");
  const t = expr.split(" ");
  monkeys.set(name, t.length === 1 ? BigInt(t[0]) : [t[0], t[1], t[2]]);
}
const ev = n => {
  const m = monkeys.get(n);
  if (typeof m === "bigint") return m;
  const a = ev(m[0]), b = ev(m[2]);
  return m[1] === "+" ? a + b : m[1] === "-" ? a - b : m[1] === "*" ? a * b : a / b;
};
const hasHumn = n => {
  if (n === "humn") return true;
  const m = monkeys.get(n);
  return typeof m !== "bigint" && (hasHumn(m[0]) || hasHumn(m[2]));
};
const solve = (n, target) => {
  if (n === "humn") return target;
  const [l, op, r] = monkeys.get(n);
  if (hasHumn(l)) {
    const v = ev(r);
    return solve(l, op === "+" ? target - v : op === "-" ? target + v : op === "*" ? target / v : target * v);
  }
  const v = ev(l);
  return solve(r, op === "+" ? target - v : op === "-" ? v - target : op === "*" ? target / v : v / target);
};
console.log(ev("root").toString());
const [l, , r] = monkeys.get("root");
console.log((hasHumn(l) ? solve(l, ev(r)) : solve(r, ev(l))).toString());
