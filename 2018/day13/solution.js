// Simulate carts tick by tick in (row, col) order; crashed carts are removed immediately.
// Part 1: first crash position; part 2: position of the last surviving cart after its tick.
const fs = require('fs');
const DIRS = [[-1, 0], [0, 1], [1, 0], [0, -1]]; // ^ > v <
const grid = fs.readFileSync(process.argv[2] || 'input.txt', 'utf8').split('\n').filter(l => l).map(l => l.split(''));
let carts = [];
grid.forEach((row, r) => row.forEach((ch, c) => {
  const d = '^>v<'.indexOf(ch);
  if (d >= 0) { carts.push({ r, c, d, t: 0, dead: false }); row[c] = d % 2 ? '-' : '|'; }
}));
let first = null;
while (carts.length > 1) {
  carts.sort((a, b) => a.r - b.r || a.c - b.c);
  for (const k of carts) {
    if (k.dead) continue;
    k.r += DIRS[k.d][0]; k.c += DIRS[k.d][1];
    const t = grid[k.r][k.c];
    if (t === '/') k.d = [1, 0, 3, 2][k.d];
    else if (t === '\\') k.d = [3, 2, 1, 0][k.d];
    else if (t === '+') { k.d = (k.d + [3, 0, 1][k.t % 3]) % 4; k.t++; }
    const o = carts.find(x => x !== k && !x.dead && x.r === k.r && x.c === k.c);
    if (o) {
      o.dead = k.dead = true;
      if (!first) first = `${k.c},${k.r}`;
    }
  }
  carts = carts.filter(k => !k.dead);
}
console.log(first);
console.log(`${carts[0].c},${carts[0].r}`);
