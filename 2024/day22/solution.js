// Part 1: simulate 2000 steps. Part 2: per buyer, record the price at the first occurrence of each 4-change window; sum and take max.
const fs = require('fs');
const MASK = (1 << 24) - 1;
const step = x => {
  x = (((x << 6) ^ x) & MASK) >>> 0;
  x = ((x >>> 5) ^ x) >>> 0;
  return (((x << 11) ^ x) & MASK) >>> 0;
};
const sums = new Int32Array(19 ** 4);
let total = 0;
for (const line of fs.readFileSync(process.argv[2] || 'input.txt', 'utf8').split(/\s+/).filter(x => x)) {
  let x = parseInt(line, 10), prev = x % 10, key = 0;
  const seen = new Uint8Array(19 ** 4);
  for (let i = 1; i <= 2000; i++) {
    x = step(x);
    const p = x % 10;
    key = (key * 19 + (p - prev + 9)) % (19 ** 4);
    prev = p;
    if (i >= 4 && !seen[key]) { seen[key] = 1; sums[key] += p; }
  }
  total += x;
}
console.log(total);
console.log(sums.reduce((a, b) => Math.max(a, b), 0));
