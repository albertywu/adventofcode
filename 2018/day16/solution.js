// Part 1: count samples matching >=3 of the 16 opcodes. Part 2: resolve opcode numbers by
// elimination over the samples, then run the test program and report register 0.
const fs = require('fs');
const NAMES = ['addr', 'addi', 'mulr', 'muli', 'banr', 'bani', 'borr', 'bori',
  'setr', 'seti', 'gtir', 'gtri', 'gtrr', 'eqir', 'eqri', 'eqrr'];

function run(op, a, b, c, regs) {
  const r = regs.slice();
  let v;
  switch (op) {
    case 'addr': v = r[a] + r[b]; break;
    case 'addi': v = r[a] + b; break;
    case 'mulr': v = r[a] * r[b]; break;
    case 'muli': v = r[a] * b; break;
    case 'banr': v = r[a] & r[b]; break;
    case 'bani': v = r[a] & b; break;
    case 'borr': v = r[a] | r[b]; break;
    case 'bori': v = r[a] | b; break;
    case 'setr': v = r[a]; break;
    case 'seti': v = a; break;
    case 'gtir': v = +(a > r[b]); break;
    case 'gtri': v = +(r[a] > b); break;
    case 'gtrr': v = +(r[a] > r[b]); break;
    case 'eqir': v = +(a === r[b]); break;
    case 'eqri': v = +(r[a] === b); break;
    default: v = +(r[a] === r[b]);
  }
  r[c] = v;
  return r;
}

const lines = fs.readFileSync(process.argv[2] || 'input.txt', 'utf8').split('\n');
const nums = s => s.match(/\d+/g).map(Number);
let i = 0, p1 = 0;
const possible = Array.from({ length: 16 }, () => new Set(NAMES));
while (i < lines.length && lines[i].startsWith('Before')) {
  const before = nums(lines[i]), [n, a, b, c] = nums(lines[i + 1]), after = nums(lines[i + 2]);
  const ok = NAMES.filter(nm => run(nm, a, b, c, before).join() === after.join());
  if (ok.length >= 3) p1++;
  for (const nm of [...possible[n]]) if (!ok.includes(nm)) possible[n].delete(nm);
  i += 4;
}
const program = lines.slice(i).filter(l => l.trim()).map(nums);
const mapping = {};
while (Object.keys(mapping).length < 16) {
  const n = possible.findIndex((s, k) => s.size === 1 && !(k in mapping));
  const nm = [...possible[n]][0];
  mapping[n] = nm;
  for (const s of possible) s.delete(nm);
}
let regs = [0, 0, 0, 0];
for (const [n, a, b, c] of program) regs = run(mapping[n], a, b, c, regs);
console.log(p1);
console.log(regs[0]);
