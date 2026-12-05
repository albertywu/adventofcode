// Day 5: BFS over microwave display values. Part 1: everything within 3 presses; part 2: closure with a 4-digit cap.
const fs = require("fs");

function press(v, b) {
  if (b === "oct") return BigInt(v.toString(8));
  if (b === "bksp") return BigInt(v.toString().slice(0, -1) || "0");
  if (b[0] === "*") return v * BigInt(b.slice(1));
  if (b[0] === "/") return v / BigInt(b.slice(1));
  if (b.includes("->")) {
    const [a, c] = b.split("->");
    return BigInt(v.toString().split(a).join(c));
  }
  return v === 0n ? BigInt(b) : BigInt(v.toString() + b);
}

const text = fs.readFileSync(process.argv[2] || "input.txt", "utf8");
const buttons = [...text.matchAll(/\[([^\]]+)\]/g)].map((m) => m[1]);
const sum = (set) => [...set].reduce((s, v) => s + v, 0n);

let seen = new Set([0n]);
let cur = new Set([0n]);
for (let i = 0; i < 3; i++) {
  const next = new Set();
  for (const v of cur) for (const b of buttons) next.add(press(v, b));
  cur = next;
  for (const v of cur) seen.add(v);
}
console.log(sum(seen).toString());

seen = new Set([0n]);
const todo = [0n];
while (todo.length) {
  const v = todo.pop();
  for (const b of buttons) {
    const w = press(v, b);
    if (w > 9999n) continue; // would exceed four digits: button does nothing
    if (!seen.has(w)) {
      seen.add(w);
      todo.push(w);
    }
  }
}
console.log(sum(seen).toString());
