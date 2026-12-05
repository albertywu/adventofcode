// Count stones per value in a Map; each blink maps counts to new values (order is irrelevant).
const fs = require("fs");
const path = process.argv[2] || "input.txt";
let c = new Map();
const add = (m, v, k) => m.set(v, (m.get(v) || 0n) + k);
for (const x of fs.readFileSync(path, "utf8").split(/\s+/).filter(Boolean)) add(c, BigInt(x), 1n);

function blink(c) {
  const n = new Map();
  for (const [v, k] of c) {
    const s = v.toString();
    if (v === 0n) add(n, 1n, k);
    else if (s.length % 2 === 0) {
      const h = s.length / 2;
      add(n, BigInt(s.slice(0, h)), k);
      add(n, BigInt(s.slice(h)), k);
    } else add(n, v * 2024n, k);
  }
  return n;
}
const total = (c) => [...c.values()].reduce((a, b) => a + b, 0n);
for (let i = 0; i < 25; i++) c = blink(c);
console.log(total(c).toString());
for (let i = 0; i < 50; i++) c = blink(c);
console.log(total(c).toString());
