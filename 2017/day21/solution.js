// Store every rotation/flip of each rule in a map; enhance the grid block by block (5 and 18 iterations).
const fs = require("fs");
const path = process.argv[2] || "input.txt";

const rot = (g) => g.map((_, r) => g.map((_, c) => g[g.length - 1 - c][r]).join(""));
const flip = (g) => g.map((row) => row.split("").reverse().join(""));
function* variants(g) {
  for (let i = 0; i < 4; i++) { yield g; yield flip(g); g = rot(g); }
}
const rules = new Map();
for (const line of fs.readFileSync(path, "utf8").split("\n")) {
  if (!line.includes("=>")) continue;
  const [a, b] = line.trim().split(" => ");
  for (const v of variants(a.split("/"))) rules.set(v.join("/"), b.split("/"));
}
function run(iters) {
  let g = [".#.", "..#", "###"];
  for (let it = 0; it < iters; it++) {
    const n = g.length, k = n % 2 === 0 ? 2 : 3, next = [];
    for (let r = 0; r < n; r += k) {
      const blocks = [];
      for (let c = 0; c < n; c += k) {
        const key = [];
        for (let i = 0; i < k; i++) key.push(g[r + i].slice(c, c + k));
        blocks.push(rules.get(key.join("/")));
      }
      for (let i = 0; i <= k; i++) next.push(blocks.map((b) => b[i]).join(""));
    }
    g = next;
  }
  return g.join("").split("#").length - 1;
}
console.log(run(5));
console.log(run(18));
