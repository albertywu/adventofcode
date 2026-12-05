// Day 17: simulate Tetris-like rocks with row bitmasks; for 10^12 rocks detect a repeat of
// (rock kind, jet index, top 40 rows) and extrapolate the height gained per cycle.
const fs = require("fs");
const jets = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim();
const SHAPES = [
  [0b0011110],
  [0b0001000, 0b0011100, 0b0001000],
  [0b0011100, 0b0000100, 0b0000100],
  [0b0010000, 0b0010000, 0b0010000, 0b0010000],
  [0b0011000, 0b0011000],
];

function heightAfter(n) {
  const rows = [];
  let j = 0, extra = 0, i = 0;
  const seen = new Map();
  const hit = (sh, y) => sh.some((r, k) => y + k < rows.length && (rows[y + k] & r));
  while (i < n) {
    let shape = SHAPES[i % 5].slice();
    let y = rows.length + 3;
    for (;;) {
      const push = jets[j]; j = (j + 1) % jets.length;
      if (push === "<") {
        const moved = shape.map(r => r << 1);
        if (!shape.some(r => r & 0b1000000) && !hit(moved, y)) shape = moved;
      } else {
        const moved = shape.map(r => r >> 1);
        if (!shape.some(r => r & 1) && !hit(moved, y)) shape = moved;
      }
      if (y > 0 && !hit(shape, y - 1)) y--; else break;
    }
    shape.forEach((r, k) => { if (y + k < rows.length) rows[y + k] |= r; else rows.push(r); });
    i++;
    const key = (i % 5) + "," + j + "," + rows.slice(-40).join(".");
    if (seen.has(key) && !extra) {
      const [pi, ph] = seen.get(key);
      const cycles = Math.floor((n - i) / (i - pi));
      extra = cycles * (rows.length - ph);
      i += cycles * (i - pi);
    } else seen.set(key, [i, rows.length]);
  }
  return rows.length + extra;
}
console.log(heightAfter(2022));
console.log(heightAfter(1000000000000));
