// Knot hash: p1 = one round on comma-separated lengths; p2 = 64 rounds on ASCII bytes + suffix, xor-densed to hex.
const fs = require("fs");
function rounds(lengths, n) {
  const lst = Array.from({ length: 256 }, (_, i) => i);
  let pos = 0, skip = 0;
  for (let r = 0; r < n; r++) {
    for (const l of lengths) {
      for (let i = 0; i < l >> 1; i++) {
        const a = (pos + i) % 256, b = (pos + l - 1 - i) % 256;
        [lst[a], lst[b]] = [lst[b], lst[a]];
      }
      pos = (pos + l + skip) % 256;
      skip++;
    }
  }
  return lst;
}
const raw = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim();
const l = rounds(raw.split(",").map(Number), 1);
console.log(l[0] * l[1]);
const sparse = rounds([...raw].map((c) => c.charCodeAt(0)).concat([17, 31, 73, 47, 23]), 64);
let out = "";
for (let i = 0; i < 16; i++) {
  let x = 0;
  for (let j = 0; j < 16; j++) x ^= sparse[i * 16 + j];
  out += x.toString(16).padStart(2, "0");
}
console.log(out);
