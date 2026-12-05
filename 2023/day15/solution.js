// Day 15: HASH algorithm; part 2 simulates 256 boxes of lenses (insertion-ordered Maps) and sums focusing power.
const fs = require("fs");
const h = s => { let v = 0; for (const ch of s) v = (v + ch.charCodeAt(0)) * 17 % 256; return v; };
const steps = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split(",");
console.log(steps.reduce((a, s) => a + h(s), 0));
const boxes = Array.from({ length: 256 }, () => new Map());
for (const s of steps) {
  if (s.endsWith("-")) boxes[h(s.slice(0, -1))].delete(s.slice(0, -1));
  else { const [label, f] = s.split("="); boxes[h(label)].set(label, Number(f)); }
}
let total = 0;
boxes.forEach((box, b) => { let i = 1; for (const f of box.values()) total += (b + 1) * i++ * f; });
console.log(total);
