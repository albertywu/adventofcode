// Day 7: bag containment graph; part 1 counts ancestors of "shiny gold", part 2 counts bags inside it (memoised DFS).
const fs = require("fs");
const rules = new Map();
for (const line of fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  if (!line.trim()) continue;
  const outer = line.split(" bags contain")[0];
  rules.set(outer, [...line.matchAll(/(\d+) (\w+ \w+) bag/g)].map((m) => [+m[1], m[2]]));
}
const goldMemo = new Map(), inMemo = new Map();
const holdsGold = (c) => {
  if (!goldMemo.has(c)) goldMemo.set(c, rules.get(c).some(([, k]) => k === "shiny gold" || holdsGold(k)));
  return goldMemo.get(c);
};
const inside = (c) => {
  if (!inMemo.has(c)) inMemo.set(c, rules.get(c).reduce((s, [n, k]) => s + n * (1 + inside(k)), 0));
  return inMemo.get(c);
};
console.log([...rules.keys()].filter(holdsGold).length);
console.log(inside("shiny gold"));
