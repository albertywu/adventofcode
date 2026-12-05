// Count paths in a DAG with memoization; part 2 multiplies segment counts through fft and dac (either order).
const fs = require('fs');
const g = new Map();
for (const l of fs.readFileSync(process.argv[2] || 'input.txt', 'utf8').split('\n')) {
  if (!l.trim()) continue;
  const [a, b] = l.split(':');
  g.set(a.trim(), b.trim().split(/\s+/));
}
const memo = new Map();
function paths(a, b) {
  if (a === b) return 1n;
  const k = a + '>' + b;
  if (memo.has(k)) return memo.get(k);
  let s = 0n;
  for (const c of g.get(a) || []) s += paths(c, b);
  memo.set(k, s);
  return s;
}
const via = (a, b, c, d) => paths(a, b) * paths(b, c) * paths(c, d);
console.log(String(paths('you', 'out')));
console.log(String(via('svr', 'fft', 'dac', 'out') + via('svr', 'dac', 'fft', 'out')));
