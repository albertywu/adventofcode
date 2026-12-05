// Walk the single path to get each track cell's distance; a cheat of length d<=L from a to b saves dist[b]-dist[a]-d.
const fs = require('fs');
const g = fs.readFileSync(process.argv[2] || 'input.txt', 'utf8').split('\n').filter(x => x);
const H = g.length, W = g[0].length;
const dist = new Int32Array(H * W).fill(-1);
let s = 0;
for (let r = 0; r < H; r++) for (let c = 0; c < W; c++) if (g[r][c] === 'S') s = r * W + c;
dist[s] = 0;
const q = [s];
for (let i = 0; i < q.length; i++) {
  const p = q[i], r = Math.floor(p / W), c = p % W;
  for (const [dr, dc] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
    const nr = r + dr, nc = c + dc;
    if (g[nr][nc] !== '#' && dist[nr * W + nc] < 0) { dist[nr * W + nc] = dist[p] + 1; q.push(nr * W + nc); }
  }
}
function count(L, need = 100) {
  let t = 0;
  for (const p of q) {
    const r = Math.floor(p / W), c = p % W;
    for (let dr = -L; dr <= L; dr++) {
      const nr = r + dr;
      if (nr < 0 || nr >= H) continue;
      const rem = L - Math.abs(dr);
      for (let dc = -rem; dc <= rem; dc++) {
        const nc = c + dc, m = Math.abs(dr) + Math.abs(dc);
        if (m < 2 || nc < 0 || nc >= W) continue;
        const e = dist[nr * W + nc];
        if (e >= 0 && e - dist[p] - m >= need) t++;
      }
    }
  }
  return t;
}
console.log(count(2));
console.log(count(20));
