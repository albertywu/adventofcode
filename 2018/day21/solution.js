// The input program is a hash loop that halts once r0 equals r3 at the single `eqrr 3 0 1` check
// (the only use of r0). Decompiled, with constants read from the input (seed = instruction 7,
// multiplier = instruction 11), each round is:
//   r4 = r3 | 65536; r3 = seed
//   repeat: r3 = ((r3 + (r4 & 255)) & 0xFFFFFF) * mult & 0xFFFFFF; stop if r4 < 256; r4 >>= 8
// The instruction 17-27 loop is just r4 //= 256, so it is replaced by a shift.
// Part 1: r3 at the first check (halts fastest). Part 2: last new r3 before the values repeat
// (halts after the most steps).
const fs = require('fs');
const prog = fs.readFileSync(process.argv[2] || 'input.txt', 'utf8').split('\n').slice(1).filter(l => l.trim()).map(l => l.split(' '));
if (prog[7][0] !== 'seti' || prog[11][0] !== 'muli' || prog[28][0] !== 'eqrr') throw new Error('unexpected program');
const seed = +prog[7][1], mult = +prog[11][2];
let r3 = 0, first = null, last = null;
const seen = new Set();
for (;;) {
  let r4 = r3 | 65536;
  r3 = seed;
  for (;;) {
    r3 = (((r3 + (r4 & 255)) % 16777216) * mult) % 16777216;
    if (r4 < 256) break;
    r4 >>= 8;
  }
  if (first === null) first = r3;
  if (seen.has(r3)) break;
  seen.add(r3);
  last = r3;
}
console.log(first);
console.log(last);
