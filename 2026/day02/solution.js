// Day 2: ring of 6 colours; sum of clockwise steps, in given order and in greedy furthest-first order.
const fs = require("fs");
const C = "roygbv";
const step = (pos, c) => (((c - pos) % 6) + 6) % 6 || 6;

const text = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim();
const seq = [...text].map((ch) => C.indexOf(ch));

let pos = 0, total = 0;
for (const c of seq) {
  const d = step(pos, c);
  total += d;
  pos = (pos + d) % 6;
}
console.log(total);

const left = Array(6).fill(0);
for (const c of seq) left[c]++;
pos = 0; total = 0;
for (let i = 0; i < seq.length; i++) {
  let best = -1, bd = 0;
  for (let c = 0; c < 6; c++) {
    if (left[c] && step(pos, c) > bd) { best = c; bd = step(pos, c); }
  }
  left[best]--;
  total += bd;
  pos = (pos + bd) % 6;
}
console.log(total);
