// Parent map; part 1 sums depths, part 2 is the tree distance between YOU's and SAN's parents.
const fs = require("fs");
const parent = new Map();
for (const line of fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean)) {
  const [a, b] = line.split(")");
  parent.set(b, a);
}

function ancestors(x) {
  const out = [];
  while (parent.has(x)) { x = parent.get(x); out.push(x); }
  return out;
}

let total = 0;
for (const x of parent.keys()) total += ancestors(x).length;
console.log(total);
const you = new Map(ancestors("YOU").map((a, i) => [a, i]));
const san = ancestors("SAN");
for (let j = 0; j < san.length; j++) {
  if (you.has(san[j])) { console.log(you.get(san[j]) + j); break; }
}
