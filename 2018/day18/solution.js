// Cellular automaton. Part 1: 10 steps. Part 2: 1e9 steps via cycle detection on grid states.
const fs = require('fs');
let g = fs.readFileSync(process.argv[2] || 'input.txt', 'utf8').split('\n').filter(l => l);
const H = g.length, W = g[0].length;

function step(g) {
  const out = [];
  for (let r = 0; r < H; r++) {
    let row = '';
    for (let c = 0; c < W; c++) {
      let t = 0, y = 0;
      for (let dr = -1; dr <= 1; dr++)
        for (let dc = -1; dc <= 1; dc++) {
          if (!dr && !dc) continue;
          const rr = r + dr, cc = c + dc;
          if (rr < 0 || rr >= H || cc < 0 || cc >= W) continue;
          if (g[rr][cc] === '|') t++;
          else if (g[rr][cc] === '#') y++;
        }
      let ch = g[r][c];
      if (ch === '.') ch = t >= 3 ? '|' : '.';
      else if (ch === '|') ch = y >= 3 ? '#' : '|';
      else ch = y >= 1 && t >= 1 ? '#' : '.';
      row += ch;
    }
    out.push(row);
  }
  return out;
}

function value(g) {
  const s = g.join('');
  let t = 0, y = 0;
  for (const ch of s) { if (ch === '|') t++; else if (ch === '#') y++; }
  return t * y;
}

const seen = new Map(), vals = [];
let p1 = null, p2, i = 0, start;
for (;;) {
  if (i === 10) p1 = value(g);
  const key = g.join('\n');
  if (seen.has(key)) {
    start = seen.get(key);
    p2 = vals[start + (1000000000 - start) % (i - start)];
    break;
  }
  seen.set(key, i);
  vals.push(value(g));
  g = step(g);
  i++;
}
if (p1 === null) p1 = 10 < vals.length ? vals[10] : vals[start + (10 - start) % (i - start)];
console.log(p1);
console.log(p2);
