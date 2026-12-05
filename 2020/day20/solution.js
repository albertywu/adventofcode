// Backtracking jigsaw over the 8 orientations of every tile; part 1 = corner id product, part 2 = sea monster scan.
const blocks = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
const ids = [], grids = [];
for (const b of blocks) {
  const l = b.split("\n");
  ids.push(BigInt(l[0].slice(5, -1)));
  grids.push(l.slice(1));
}
const rot = (g) => g[0].split("").map((_, c) => g.map((_, r) => g[g.length - 1 - r][c]).join(""));
const flip = (g) => g.map((row) => [...row].reverse().join(""));
function orients(g) {
  const out = [];
  for (let i = 0; i < 4; i++) { out.push(g, flip(g)); g = rot(g); }
  return out;
}
const ors = grids.map(orients);
const n = ids.length, side = Math.round(Math.sqrt(n));
const placed = new Array(n).fill(null), used = new Array(n).fill(false);
const col = (g, i) => g.map((row) => row[i]).join("");
const get = (pos) => ors[placed[pos][0]][placed[pos][1]];
function solve(pos) {
  if (pos === n) return true;
  const r = Math.floor(pos / side), c = pos % side;
  for (let t = 0; t < n; t++) {
    if (used[t]) continue;
    for (let o = 0; o < 8; o++) {
      const g = ors[t][o];
      if (c && col(get(pos - 1), g[0].length - 1) !== col(g, 0)) continue;
      if (r && get(pos - side)[g.length - 1] !== g[0]) continue;
      used[t] = true;
      placed[pos] = [t, o];
      if (solve(pos + 1)) return true;
      used[t] = false;
    }
  }
  return false;
}
solve(0);
let p = 1n;
for (const pos of [0, side - 1, n - side, n - 1]) p *= ids[placed[pos][0]];
console.log(String(p));
const image = [];
for (let r = 0; r < side; r++)
  for (let k = 1; k < 9; k++) {
    let s = "";
    for (let c = 0; c < side; c++) s += get(r * side + c)[k].slice(1, 9);
    image.push(s);
  }
const monster = ["                  # ", "#    ##    ##    ###", " #  #  #  #  #  #   "];
const cells = [];
monster.forEach((row, r) => [...row].forEach((ch, c) => { if (ch === "#") cells.push([r, c]); }));
const total = image.join("").split("#").length - 1;
for (const g of orients(image)) {
  const hit = new Set();
  for (let r = 0; r < g.length - 2; r++)
    for (let c = 0; c < g[0].length - 19; c++)
      if (cells.every(([dr, dc]) => g[r + dr][c + dc] === "#")) for (const [dr, dc] of cells) hit.add((r + dr) * 1000 + c + dc);
  if (hit.size) { console.log(String(total - hit.size)); break; }
}
