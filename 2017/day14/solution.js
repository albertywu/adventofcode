// Build the 128x128 grid from knot hashes (rows keyed "key-N"), count set bits, then count 4-connected regions by flood fill.
const fs = require("fs");
function knotHash(s) {
  const lengths = [...s].map(c => c.charCodeAt(0)).concat([17, 31, 73, 47, 23]);
  const lst = Array.from({ length: 256 }, (_, i) => i);
  let pos = 0, skip = 0;
  for (let round = 0; round < 64; round++) {
    for (const ln of lengths) {
      for (let i = 0; i < ln >> 1; i++) {
        const a = (pos + i) % 256, b = (pos + ln - 1 - i) % 256;
        [lst[a], lst[b]] = [lst[b], lst[a]];
      }
      pos = (pos + ln + skip) % 256;
      skip++;
    }
  }
  const out = [];
  for (let b = 0; b < 16; b++) out.push(lst.slice(b * 16, b * 16 + 16).reduce((x, y) => x ^ y, 0));
  return out;
}
const key = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim();
const grid = [];
let p1 = 0;
for (let r = 0; r < 128; r++) {
  const row = [];
  for (const b of knotHash(`${key}-${r}`)) {
    for (let k = 7; k >= 0; k--) { const v = (b >> k) & 1; row.push(v === 1); p1 += v; }
  }
  grid.push(row);
}
let regions = 0;
for (let r = 0; r < 128; r++) {
  for (let c = 0; c < 128; c++) {
    if (!grid[r][c]) continue;
    regions++;
    grid[r][c] = false;
    const stack = [[r, c]];
    while (stack.length) {
      const [y, x] = stack.pop();
      for (const [ny, nx] of [[y + 1, x], [y - 1, x], [y, x + 1], [y, x - 1]]) {
        if (ny >= 0 && ny < 128 && nx >= 0 && nx < 128 && grid[ny][nx]) { grid[ny][nx] = false; stack.push([ny, nx]); }
      }
    }
  }
}
console.log(p1);
console.log(regions);
