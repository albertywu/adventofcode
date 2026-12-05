// Part 1: min XOR-subset of buttons. Part 2: parity halving: f(t) = min over button subsets S whose
// effect matches t mod 2 (and <= t) of |S| + 2*f((t - effect(S)) / 2), memoized.
const fs = require('fs');
const INF = 1e9;
function solve1(diag, btns) {
  let target = 0;
  [...diag].forEach((c, i) => { if (c === '#') target |= 1 << i; });
  const masks = btns.map(b => b.reduce((a, x) => a | (1 << x), 0));
  let best = INF;
  for (let m = 0; m < 1 << masks.length; m++) {
    let v = 0, cnt = 0;
    for (let i = 0; i < masks.length; i++) if (m >> i & 1) { v ^= masks[i]; cnt++; }
    if (v === target && cnt < best) best = cnt;
  }
  return best;
}
function solve2(btns, goal) {
  const n = goal.length, byParity = new Map();
  for (let m = 0; m < 1 << btns.length; m++) {
    const eff = new Array(n).fill(0); let cnt = 0;
    btns.forEach((b, i) => { if (m >> i & 1) { cnt++; for (const x of b) eff[x]++; } });
    const key = eff.map(e => e & 1).join(',');
    if (!byParity.has(key)) byParity.set(key, []);
    byParity.get(key).push([cnt, eff]);
  }
  const memo = new Map();
  function f(t) {
    if (t.every(x => x === 0)) return 0;
    const k = t.join(',');
    if (memo.has(k)) return memo.get(k);
    let best = INF;
    for (const [cnt, eff] of byParity.get(t.map(x => x & 1).join(',')) || []) {
      if (eff.every((e, i) => e <= t[i])) {
        const r = f(t.map((x, i) => (x - eff[i]) / 2));
        if (r < INF && cnt + 2 * r < best) best = cnt + 2 * r;
      }
    }
    memo.set(k, best);
    return best;
  }
  return f(goal);
}
let p1 = 0, p2 = 0;
for (const line of fs.readFileSync(process.argv[2] || 'input.txt', 'utf8').split('\n')) {
  if (!line.trim()) continue;
  const diag = line.match(/\[([.#]+)\]/)[1];
  const btns = [...line.matchAll(/\(([\d,]+)\)/g)].map(m => m[1].split(',').map(Number));
  const goal = line.match(/\{([\d,]+)\}/)[1].split(',').map(Number);
  p1 += solve1(diag, btns);
  p2 += solve2(btns, goal);
}
console.log(p1);
console.log(p2);
