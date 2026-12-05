// Opcode machine with a bound instruction pointer. Part 1: run the program to halt.
// Part 2: with r0=1 the program first computes a big target number into a register (init code),
// then loops to sum its divisors. Run until the main loop is entered (ip back at 1), take the
// largest register as the target, and sum its divisors directly.
const fs = require('fs');

function execute(op, a, b, c, r) {
  switch (op) {
    case 'addr': r[c] = r[a] + r[b]; break;
    case 'addi': r[c] = r[a] + b; break;
    case 'mulr': r[c] = r[a] * r[b]; break;
    case 'muli': r[c] = r[a] * b; break;
    case 'banr': r[c] = r[a] & r[b]; break;
    case 'bani': r[c] = r[a] & b; break;
    case 'borr': r[c] = r[a] | r[b]; break;
    case 'bori': r[c] = r[a] | b; break;
    case 'setr': r[c] = r[a]; break;
    case 'seti': r[c] = a; break;
    case 'gtir': r[c] = +(a > r[b]); break;
    case 'gtri': r[c] = +(r[a] > b); break;
    case 'gtrr': r[c] = +(r[a] > r[b]); break;
    case 'eqir': r[c] = +(a === r[b]); break;
    case 'eqri': r[c] = +(r[a] === b); break;
    case 'eqrr': r[c] = +(r[a] === r[b]); break;
  }
}

function run(prog, ipreg, r0, stopAtLoop) {
  const r = [r0, 0, 0, 0, 0, 0];
  let ip = 0, steps = 0;
  while (ip >= 0 && ip < prog.length) {
    if (stopAtLoop && ip === 1 && steps > 1) return r;
    r[ipreg] = ip;
    const [op, a, b, c] = prog[ip];
    execute(op, a, b, c, r);
    ip = r[ipreg] + 1;
    steps++;
  }
  return r;
}

const lines = fs.readFileSync(process.argv[2] || 'input.txt', 'utf8').split('\n');
const ipreg = parseInt(lines[0].split(' ')[1]);
const prog = lines.slice(1).filter(l => l.trim()).map(l => { const p = l.split(' '); return [p[0], +p[1], +p[2], +p[3]]; });
console.log(run(prog, ipreg, 0, false)[0]);
const n = Math.max(...run(prog, ipreg, 1, true));
let sum = 0;
for (let d = 1; d <= n; d++) if (n % d === 0) sum += d;
console.log(sum);
