// Part 1: run the coprocessor program and count mul. Part 2: the program counts composites in b, b+step, ..., c;
// run the init prefix with a=1 to get b and c, read the step from the loop's "sub b -N", then count them directly.
const fs = require("fs");
const prog = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")
  .filter((l) => l.trim()).map((l) => l.trim().split(/\s+/));
const val = (regs, x) => (/^[a-z]$/.test(x) ? regs[x] : parseInt(x));

function run(regs, stopPc) {
  let pc = 0, muls = 0;
  while (pc >= 0 && pc < prog.length) {
    if (pc === stopPc) break;
    const [op, x, y] = prog[pc];
    if (op === "set") regs[x] = val(regs, y);
    else if (op === "sub") regs[x] -= val(regs, y);
    else if (op === "mul") { regs[x] *= val(regs, y); muls++; }
    else if (op === "jnz" && val(regs, x) !== 0) { pc += val(regs, y); continue; }
    pc++;
  }
  return muls;
}
const fresh = () => Object.fromEntries([..."abcdefgh"].map((r) => [r, 0]));
console.log(run(fresh()));

const regs = fresh();
regs.a = 1;
run(regs, 8); // the outer loop starts at "set f 1"
const step = -parseInt(prog[prog.length - 2][2]);
const composite = (n) => { for (let d = 2; d * d <= n; d++) if (n % d === 0) return true; return false; };
let count = 0;
for (let n = regs.b; n <= regs.c; n += step) if (composite(n)) count++;
console.log(count);
