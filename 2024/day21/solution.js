// Per keypad move, try horizontal-first and vertical-first (skipping the gap); memoised cost over N directional layers.
const fs = require('fs');
const mk = rows => { const m = {}; rows.forEach((row, r) => [...row].forEach((c, i) => m[c] = [r, i])); return m; };
const NUM = mk(["789", "456", "123", " 0A"]), DIR = mk([" ^A", "<v>"]);

function moves(pad, a, b) {
  const [r1, c1] = pad[a], [r2, c2] = pad[b], gap = pad[' '];
  const v = (r2 > r1 ? 'v' : '^').repeat(Math.abs(r2 - r1));
  const h = (c2 > c1 ? '>' : '<').repeat(Math.abs(c2 - c1));
  const out = new Set();
  if (!(r1 === gap[0] && c2 === gap[1])) out.add(h + v + 'A');
  if (!(r2 === gap[0] && c1 === gap[1])) out.add(v + h + 'A');
  return out;
}
const memo = new Map();
function cost(seq, depth) {
  if (depth === 0) return seq.length;
  const key = seq + '|' + depth;
  if (memo.has(key)) return memo.get(key);
  let t = 0;
  const s = 'A' + seq;
  for (let i = 0; i < seq.length; i++) {
    let best = Infinity;
    for (const m of moves(DIR, s[i], s[i + 1])) best = Math.min(best, cost(m, depth - 1));
    t += best;
  }
  memo.set(key, t);
  return t;
}
function solve(codes, robots) {
  let total = 0;
  for (const code of codes) {
    let n = 0;
    const s = 'A' + code;
    for (let i = 0; i < code.length; i++) {
      let best = Infinity;
      for (const m of moves(NUM, s[i], s[i + 1])) best = Math.min(best, cost(m, robots));
      n += best;
    }
    total += n * parseInt(code.slice(0, -1), 10);
  }
  return total;
}
const codes = fs.readFileSync(process.argv[2] || 'input.txt', 'utf8').split(/\s+/).filter(x => x);
console.log(solve(codes, 2));
console.log(solve(codes, 25));
