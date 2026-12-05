// Simulate bots: hand out chips, any bot holding two chips fires per its low/high rule until none can.
const fs = require("fs");
const lines = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean);
const chips = new Map(), rules = new Map(), out = new Map();
for (const l of lines) {
  const n = l.match(/\d+/g).map(Number), w = l.split(" ");
  if (l.startsWith("value")) {
    if (!chips.has(n[1])) chips.set(n[1], []);
    chips.get(n[1]).push(n[0]);
  } else rules.set(n[0], [[w[5], n[1]], [w[10], n[2]]]);
}
const stack = [...chips].filter(([, c]) => c.length === 2).map(([b]) => b);
function give(kind, i, v) {
  if (kind === "output") { out.set(i, v); return; }
  if (!chips.has(i)) chips.set(i, []);
  chips.get(i).push(v);
  if (chips.get(i).length === 2) stack.push(i);
}
let p1 = null;
while (stack.length) {
  const b = stack.pop();
  const [lo, hi] = chips.get(b).sort((a, c) => a - c);
  chips.set(b, []);
  if (lo === 17 && hi === 61) p1 = b;
  const [l, h] = rules.get(b);
  give(l[0], l[1], lo); give(h[0], h[1], hi);
}
console.log(p1);
console.log(out.get(0) * out.get(1) * out.get(2));
