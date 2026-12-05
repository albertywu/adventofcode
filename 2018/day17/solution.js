// Iterative water flow: a stack of falling streams; each stream falls until it lands, then
// spreads sideways, rising a row at a time while bounded by walls on both sides (settled ~).
// An unbounded row becomes flowing water (|) and spawns new streams at its open edges.
const fs = require('fs');
const cells = [];
for (const l of fs.readFileSync(process.argv[2] || 'input.txt', 'utf8').split('\n')) {
  if (!l) continue;
  const [a, b0, b1] = l.match(/\d+/g).map(Number);
  for (let b = b0; b <= b1; b++) cells.push(l[0] === 'x' ? [a, b] : [b, a]);
}
const ys = cells.map(c => c[1]), xs = cells.map(c => c[0]);
const minY = Math.min(...ys), maxY = Math.max(...ys);
const minX = Math.min(...xs) - 2, maxX = Math.max(...xs) + 2;
const w = maxX - minX + 1;
const g = Array.from({ length: maxY + 2 }, () => new Array(w).fill('.'));
for (const [x, y] of cells) g[y][x - minX] = '#';
const solid = ch => ch === '#' || ch === '~';
const stack = [[500 - minX, 0]];
while (stack.length) {
  let [x, y] = stack.pop();
  while (y < maxY && g[y + 1][x] === '.') { y++; g[y][x] = '|'; }
  if (y >= maxY || g[y + 1][x] === '|') continue;
  for (;;) {
    let lo = x;
    while (solid(g[y + 1][lo]) && g[y][lo - 1] !== '#') lo--;
    let hi = x;
    while (solid(g[y + 1][hi]) && g[y][hi + 1] !== '#') hi++;
    const leftWall = g[y][lo - 1] === '#' && solid(g[y + 1][lo]);
    const rightWall = g[y][hi + 1] === '#' && solid(g[y + 1][hi]);
    if (leftWall && rightWall) {
      for (let i = lo; i <= hi; i++) g[y][i] = '~';
      y--;
      g[y][x] = '|';
      continue;
    }
    for (let i = lo; i <= hi; i++) g[y][i] = '|';
    if (!leftWall && g[y + 1][lo] === '.') stack.push([lo, y]);
    if (!rightWall && g[y + 1][hi] === '.') stack.push([hi, y]);
    break;
  }
}
let flow = 0, still = 0;
for (let y = minY; y <= maxY; y++) for (const ch of g[y]) { if (ch === '~') still++; if (ch === '~' || ch === '|') flow++; }
console.log(flow);
console.log(still);
