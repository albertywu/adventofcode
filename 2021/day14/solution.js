// Track counts of adjacent pairs instead of the polymer; each step maps pair AB -> AC and CB.
const fs = require("fs");

function solve(template, rules, steps) {
  let pairs = new Map();
  const add = (m, k, n) => m.set(k, (m.get(k) || 0) + n);
  for (let i = 0; i + 1 < template.length; i++) add(pairs, template.slice(i, i + 2), 1);
  for (let s = 0; s < steps; s++) {
    const next = new Map();
    for (const [p, n] of pairs) {
      const c = rules.get(p);
      add(next, p[0] + c, n);
      add(next, c + p[1], n);
    }
    pairs = next;
  }
  const letters = new Map();
  for (const [p, n] of pairs) add(letters, p[0], n);
  add(letters, template[template.length - 1], 1);
  const v = [...letters.values()];
  return Math.max(...v) - Math.min(...v);
}

const [head, body] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
const rules = new Map(body.split("\n").map((l) => l.split(" -> ")));
console.log(solve(head, rules, 10));
console.log(solve(head, rules, 40));
