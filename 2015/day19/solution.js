// Part 1: apply every rule at every match, count distinct results.
// Part 2: the grammar is binary-ish except Rn/Ar (parens) and Y (comma): steps = tokens - #Rn - #Ar - 2*#Y - 1.
const fs = require("fs");
const [rulesTxt, molRaw] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
const rules = rulesTxt.split("\n").map(l => l.split(" => "));
const mol = molRaw.trim();
const out = new Set();
for (const [a, b] of rules) {
  let i = mol.indexOf(a);
  while (i !== -1) {
    out.add(mol.slice(0, i) + b + mol.slice(i + a.length));
    i = mol.indexOf(a, i + 1);
  }
}
console.log(out.size);
const tokens = mol.match(/[A-Z][a-z]?/g);
const count = t => tokens.filter(x => x === t).length;
console.log(tokens.length - count("Rn") - count("Ar") - 2 * count("Y") - 1);
