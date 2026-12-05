// Enumerate all equipment loadouts; min cost that wins (part 1), max cost that loses (part 2).
const [bh, bd, ba] = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").match(/\d+/g).map(Number);
const W = [[8,4,0],[10,5,0],[25,6,0],[40,7,0],[74,8,0]];
const A = [[0,0,0],[13,0,1],[31,0,2],[53,0,3],[75,0,4],[102,0,5]];
const R = [[25,1,0],[50,2,0],[100,3,0],[20,0,1],[40,0,2],[80,0,3]];
const ceil = (a, b) => Math.ceil(a / b);
let best = Infinity, worst = 0;
for (const w of W) for (const a of A) for (let m = 0; m < 64; m++) {
  const items = [w, a];
  for (let i = 0; i < 6; i++) if (m >> i & 1) items.push(R[i]);
  if (items.length > 4) continue;
  const [c, d, ar] = [0, 1, 2].map(k => items.reduce((s, it) => s + it[k], 0));
  const pt = ceil(bh, Math.max(1, d - ba)), bt = ceil(100, Math.max(1, bd - ar));
  if (pt <= bt) best = Math.min(best, c); else worst = Math.max(worst, c);
}
console.log(best);
console.log(worst);
