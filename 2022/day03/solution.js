// Priority of the item common to both rucksack halves (p1) / to each group of three rucksacks (p2).
const fs = require("fs");
const lines = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter((l) => l);
const prio = (c) => (c >= "a" ? c.charCodeAt(0) - 96 : c.charCodeAt(0) - 38);
const common = (strs) => [...strs[0]].find((c) => strs.every((s) => s.includes(c)));
let p1 = 0, p2 = 0;
for (const l of lines) {
  const h = l.length / 2;
  p1 += prio(common([l.slice(0, h), l.slice(h)]));
}
for (let i = 0; i < lines.length; i += 3) p2 += prio(common(lines.slice(i, i + 3)));
console.log(p1);
console.log(p2);
