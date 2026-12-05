// Part 1: count triangles containing a node starting with 't'. Part 2: maximum clique via Bron-Kerbosch with pivoting.
const fs = require('fs');
const adj = new Map();
const add = (a, b) => { if (!adj.has(a)) adj.set(a, new Set()); adj.get(a).add(b); };
for (const line of fs.readFileSync(process.argv[2] || 'input.txt', 'utf8').split(/\s+/).filter(x => x)) {
  const [a, b] = line.split('-');
  add(a, b); add(b, a);
}
const inter = (s, t) => new Set([...s].filter(x => t.has(x)));
let count = 0;
for (const a of adj.keys()) for (const b of adj.get(a)) {
  if (b <= a) continue;
  for (const c of adj.get(a)) {
    if (c <= b || !adj.get(b).has(c)) continue;
    if ([a, b, c].some(n => n[0] === 't')) count++;
  }
}
console.log(count);

let best = [];
function bk(r, p, x) {
  if (p.size === 0 && x.size === 0) { if (r.length > best.length) best = r; return; }
  let u = null, ub = -1;
  for (const v of [...p, ...x]) { const k = inter(adj.get(v), p).size; if (k > ub) { ub = k; u = v; } }
  for (const v of [...p].filter(v => !adj.get(u).has(v))) {
    bk([...r, v], inter(p, adj.get(v)), inter(x, adj.get(v)));
    p.delete(v); x.add(v);
  }
}
bk([], new Set(adj.keys()), new Set());
console.log(best.sort().join(','));
