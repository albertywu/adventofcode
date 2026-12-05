// Hex grid in axial coordinates: flip tiles per path, then 100 rounds of the black-tile automaton.
const D = { e: [1, 0], w: [-1, 0], ne: [1, -1], nw: [0, -1], se: [0, 1], sw: [-1, 1] };
const key = (q, r) => q * 10000 + r;
let black = new Set();
for (const line of require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean)) {
  let q = 0, r = 0;
  for (let i = 0; i < line.length;) {
    const k = "ns".includes(line[i]) ? line.slice(i, i + 2) : line[i];
    i += k.length;
    q += D[k][0]; r += D[k][1];
  }
  const p = key(q, r);
  if (black.has(p)) black.delete(p); else black.add(p);
}
console.log(String(black.size));
for (let day = 0; day < 100; day++) {
  const cnt = new Map();
  for (const p of black) {
    const q = Math.round(p / 10000), r = p - q * 10000;
    for (const [dq, dr] of Object.values(D)) {
      const n = key(q + dq, r + dr);
      cnt.set(n, (cnt.get(n) || 0) + 1);
    }
  }
  const next = new Set();
  for (const [p, n] of cnt) if (n === 2 || (n === 1 && black.has(p))) next.add(p);
  black = next;
}
console.log(String(black.size));
