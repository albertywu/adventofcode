// Intersect ingredient sets per allergen; part 1 counts uses of non-candidates, part 2 resolves allergens by elimination.
const foods = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n").map((l) => {
  const [ing, al] = l.replace(/\)$/, "").split(" (contains ");
  return [ing.split(" "), al.split(", ")];
});
const cand = new Map();
for (const [ing, als] of foods)
  for (const a of als) {
    const s = new Set(ing);
    cand.set(a, cand.has(a) ? new Set([...cand.get(a)].filter((x) => s.has(x))) : s);
  }
const risky = new Set();
for (const s of cand.values()) for (const x of s) risky.add(x);
let count = 0;
for (const [ing] of foods) for (const i of ing) if (!risky.has(i)) count++;
console.log(String(count));
const res = new Map();
while (cand.size) {
  const a = [...cand.keys()].find((k) => cand.get(k).size === 1);
  const i = [...cand.get(a)][0];
  cand.delete(a);
  res.set(a, i);
  for (const s of cand.values()) s.delete(i);
}
console.log([...res.keys()].sort().map((a) => res.get(a)).join(","));
