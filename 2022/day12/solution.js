// One BFS from E walking downhill in reverse (can step to neighbor if its height >= current-1): p1 = distance to S, p2 = nearest 'a'.
const fs = require("fs");
const g = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter((l) => l);
const R = g.length, C = g[0].length;
const height = (ch) => (ch === "S" ? 97 : ch === "E" ? 122 : ch.charCodeAt(0));
let S, E;
for (let r = 0; r < R; r++)
  for (let c = 0; c < C; c++) {
    if (g[r][c] === "S") S = [r, c];
    if (g[r][c] === "E") E = [r, c];
  }
const dist = Array.from({ length: R }, () => new Array(C).fill(-1));
dist[E[0]][E[1]] = 0;
const q = [E];
let p1 = null, p2 = null;
for (let i = 0; i < q.length; i++) {
  const [r, c] = q[i];
  const h = height(g[r][c]);
  if (r === S[0] && c === S[1]) p1 = dist[r][c];
  if (p2 === null && h === 97) p2 = dist[r][c];
  for (const [nr, nc] of [[r + 1, c], [r - 1, c], [r, c + 1], [r, c - 1]])
    if (nr >= 0 && nr < R && nc >= 0 && nc < C && dist[nr][nc] < 0 && height(g[nr][nc]) >= h - 1) {
      dist[nr][nc] = dist[r][c] + 1;
      q.push([nr, nc]);
    }
}
console.log(p1);
console.log(p2);
