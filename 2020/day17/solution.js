// Sparse Conway cubes: coordinates packed in one integer (6 bits each); count neighbours of active cells.
const grid = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n");
function run(dim) {
  const OFF = 16;
  const pack = (cs) => cs.reduce((k, c, i) => k + (c + OFF) * 64 ** i, 0);
  let active = new Set();
  grid.forEach((row, y) => [...row].forEach((c, x) => { if (c === "#") active.add(pack([x, y, ...Array(dim - 2).fill(0)])); }));
  const deltas = [];
  const gen = (i, acc) => {
    if (i === dim) { if (acc !== 0) deltas.push(acc); return; }
    for (const d of [-1, 0, 1]) gen(i + 1, acc + d * 64 ** i);
  };
  gen(0, 0);
  for (let it = 0; it < 6; it++) {
    const cnt = new Map();
    for (const p of active) for (const d of deltas) cnt.set(p + d, (cnt.get(p + d) || 0) + 1);
    const next = new Set();
    for (const [p, n] of cnt) if (n === 3 || (n === 2 && active.has(p))) next.add(p);
    active = next;
  }
  return active.size;
}
console.log(String(run(3)));
console.log(String(run(4)));
