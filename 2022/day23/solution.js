// Day 23: simulate elf proposal rounds on a set of coordinates; part 1 = empty tiles in the bounding box after
// 10 rounds, part 2 = first round in which nobody moves.
const fs = require("fs");
const B = 20000;
const enc = (r, c) => (r + 10000) * B + (c + 10000);
let elves = [];
fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").forEach((line, r) => {
  for (let c = 0; c < line.length; c++) if (line[c] === "#") elves.push([r, c]);
});
const RULES = [
  [[[-1, -1], [-1, 0], [-1, 1]], [-1, 0]], [[[1, -1], [1, 0], [1, 1]], [1, 0]],
  [[[-1, -1], [0, -1], [1, -1]], [0, -1]], [[[-1, 1], [0, 1], [1, 1]], [0, 1]],
];
const AROUND = [];
for (const dr of [-1, 0, 1]) for (const dc of [-1, 0, 1]) if (dr || dc) AROUND.push([dr, dc]);

let k = 0, moved = true;
while (moved) {
  const occ = new Set(elves.map(([r, c]) => enc(r, c)));
  const props = new Array(elves.length).fill(null);
  const count = new Map();
  elves.forEach(([r, c], idx) => {
    if (!AROUND.some(([dr, dc]) => occ.has(enc(r + dr, c + dc)))) return;
    for (let i = 0; i < 4; i++) {
      const [cells, [sr, sc]] = RULES[(k + i) % 4];
      if (!cells.some(([dr, dc]) => occ.has(enc(r + dr, c + dc)))) {
        props[idx] = [r + sr, c + sc];
        const key = enc(r + sr, c + sc);
        count.set(key, (count.get(key) || 0) + 1);
        break;
      }
    }
  });
  moved = false;
  elves = elves.map((e, idx) => {
    const p = props[idx];
    if (p && count.get(enc(p[0], p[1])) === 1) { moved = true; return p; }
    return e;
  });
  k++;
  if (k === 10) {
    const rs = elves.map(e => e[0]), cs = elves.map(e => e[1]);
    console.log((Math.max(...rs) - Math.min(...rs) + 1) * (Math.max(...cs) - Math.min(...cs) + 1) - elves.length);
  }
}
console.log(k);
