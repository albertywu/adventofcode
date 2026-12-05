// Per region: reject if present cells exceed the area, accept if every present fits in its own
// 3x3 block, otherwise exact backtracking (fill the first free cell with a piece, or leave it empty).
const fs = require('fs');
const text = fs.readFileSync(process.argv[2] || 'input.txt', 'utf8');
const shapes = [];
for (const b of text.trim().split('\n\n')) {
  const lines = b.split('\n');
  if (/^\d+:$/.test(lines[0].trim())) {
    const cells = [];
    lines.slice(1).forEach((row, r) => [...row].forEach((ch, c) => { if (ch === '#') cells.push([r, c]); }));
    shapes.push(cells);
  }
}
function orientations(cells) {
  const seen = new Map();
  let cur = cells;
  for (let f = 0; f < 2; f++) {
    for (let k = 0; k < 4; k++) {
      cur = cur.map(([r, c]) => [c, -r]);
      const mr = Math.min(...cur.map(p => p[0])), mc = Math.min(...cur.map(p => p[1]));
      const norm = cur.map(([r, c]) => [r - mr, c - mc]).sort((a, b) => a[0] - b[0] || a[1] - b[1]);
      seen.set(JSON.stringify(norm), norm);
    }
    cur = cur.map(([r, c]) => [r, -c]);
  }
  return [...seen.values()].map(o => o.map(([r, c]) => [r - o[0][0], c - o[0][1]]));
}
const orients = shapes.map(orientations);
function fits(w, h, counts0) {
  const grid = new Array(w * h).fill(false), counts = counts0.slice();
  const slack0 = w * h - counts.reduce((a, n, i) => a + n * shapes[i].length, 0);
  function rec(pos, slack) {
    while (pos < w * h && grid[pos]) pos++;
    if (counts.every(n => n === 0)) return true;
    if (pos >= w * h) return false;
    const r = Math.floor(pos / w), c = pos % w;
    for (let k = 0; k < counts.length; k++) {
      if (counts[k] === 0) continue;
      for (const o of orients[k]) {
        const cells = [];
        let ok = true;
        for (const [dr, dc] of o) {
          const rr = r + dr, cc = c + dc;
          if (rr < 0 || rr >= h || cc < 0 || cc >= w || grid[rr * w + cc]) { ok = false; break; }
          cells.push(rr * w + cc);
        }
        if (!ok) continue;
        for (const x of cells) grid[x] = true;
        counts[k]--;
        const res = rec(pos + 1, slack);
        counts[k]++;
        for (const x of cells) grid[x] = false;
        if (res) return true;
      }
    }
    if (slack > 0) {
      grid[pos] = true;
      const res = rec(pos + 1, slack - 1);
      grid[pos] = false;
      return res;
    }
    return false;
  }
  return rec(0, slack0);
}
let p1 = 0;
for (const l of text.split('\n')) {
  const m = l.match(/^(\d+)x(\d+):\s*(.*)$/);
  if (!m) continue;
  const w = +m[1], h = +m[2], counts = m[3].split(/\s+/).map(Number);
  const area = counts.reduce((a, n, i) => a + n * shapes[i].length, 0);
  if (area > w * h) continue;
  if (Math.floor(w / 3) * Math.floor(h / 3) >= counts.reduce((a, b) => a + b, 0) || fits(w, h, counts)) p1++;
}
console.log(p1);
console.log('*');
