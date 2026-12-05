// Day 9: part 1 compacts block by block with two pointers; part 2 moves whole files (highest id first) into the leftmost fitting gap.
const s = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim();
const blocks = [], files = [], gaps = [];
for (let i = 0; i < s.length; i++) {
  const n = Number(s[i]);
  if (i % 2 === 0) { files.push([blocks.length, n]); for (let k = 0; k < n; k++) blocks.push(i / 2); }
  else { gaps.push([blocks.length, n]); for (let k = 0; k < n; k++) blocks.push(-1); }
}
const b = blocks.slice();
let i = 0, j = b.length - 1;
for (;;) {
  while (i < j && b[i] !== -1) i++;
  while (i < j && b[j] === -1) j--;
  if (i >= j) break;
  b[i] = b[j]; b[j] = -1;
}
let p1 = 0;
b.forEach((v, k) => { if (v >= 0) p1 += k * v; });
console.log(p1);
let p2 = 0;
for (let fid = files.length - 1; fid >= 0; fid--) {
  let [pos, n] = files[fid];
  for (const g of gaps) {
    if (g[0] >= pos) break;
    if (g[1] >= n) { pos = g[0]; g[0] += n; g[1] -= n; break; }
  }
  p2 += fid * (pos * n + n * (n - 1) / 2);
}
console.log(p2);
