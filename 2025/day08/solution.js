// Sort all pairs by distance, union-find: p1 = product of 3 largest circles after K links (K=10 for the 20-box example, else 1000);
// p2 = product of X coords of the pair whose link merges everything into one circuit.
const fs = require("fs");
const pts = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean).map((l) => l.split(",").map(Number));
const n = pts.length;
const K = n === 20 ? 10 : 1000;
const pairs = [];
for (let i = 0; i < n; i++)
  for (let j = i + 1; j < n; j++) {
    const d = (pts[i][0] - pts[j][0]) ** 2 + (pts[i][1] - pts[j][1]) ** 2 + (pts[i][2] - pts[j][2]) ** 2;
    pairs.push([d, i, j]);
  }
pairs.sort((a, b) => a[0] - b[0]);
const parent = Array.from({ length: n }, (_, i) => i);
const size = new Array(n).fill(1);
const find = (x) => {
  while (parent[x] !== x) { parent[x] = parent[parent[x]]; x = parent[x]; }
  return x;
};
let comps = n, p1 = null, p2 = null;
for (let idx = 0; idx < pairs.length; idx++) {
  const [, i, j] = pairs[idx];
  let a = find(i), b = find(j);
  if (a !== b) {
    if (size[a] < size[b]) [a, b] = [b, a];
    parent[b] = a;
    size[a] += size[b];
    if (--comps === 1) p2 = pts[i][0] * pts[j][0];
  }
  if (idx + 1 === K) {
    const top = [];
    for (let r = 0; r < n; r++) if (find(r) === r) top.push(size[r]);
    top.sort((x, y) => y - x);
    p1 = top[0] * top[1] * top[2];
  }
  if (p1 !== null && p2 !== null) break;
}
console.log(String(p1));
console.log(String(p2));
