// Assembunny interpreter with tgl; a peephole fuses the cpy/inc/dec/jnz multiply loop so a=12 runs instantly.
const fs = require("fs");
const path = process.argv[2] || "input.txt";
const src = fs.readFileSync(path, "utf8").trim().split("\n").map((l) => l.split(" "));
const REGS = "abcd";

function run(a0) {
  const prog = src.map((i) => i.slice());
  const reg = { a: a0, b: 0, c: 0, d: 0 };
  const isReg = (x) => x in reg;
  const val = (x) => (isReg(x) ? reg[x] : parseInt(x, 10));

  // cpy X C; inc A; dec C; jnz C -2; dec D; jnz D -5  =>  A += X*D, C = D = 0.
  function fuse(pc) {
    const w = prog.slice(pc, pc + 6);
    if (w.length < 6 || w.map((i) => i[0]).join() !== "cpy,inc,dec,jnz,dec,jnz") return false;
    const [x, c] = [w[0][1], w[0][2]];
    const [a, d] = [w[1][1], w[4][1]];
    if (!(w[2][1] === c && w[3][1] === c && w[3][2] === "-2" && w[5][1] === d && w[5][2] === "-5")) return false;
    if (!(isReg(a) && isReg(c) && isReg(d) && new Set([a, c, d]).size === 3 && x !== d)) return false;
    reg[a] += val(x) * reg[d];
    reg[c] = 0;
    reg[d] = 0;
    return true;
  }

  let pc = 0;
  while (pc >= 0 && pc < prog.length) {
    const op = prog[pc];
    const o = op[0];
    if (o === "cpy" && fuse(pc)) { pc += 6; continue; }
    if (o === "cpy") { if (isReg(op[2])) reg[op[2]] = val(op[1]); }
    else if (o === "inc") { if (isReg(op[1])) reg[op[1]]++; }
    else if (o === "dec") { if (isReg(op[1])) reg[op[1]]--; }
    else if (o === "jnz") { if (val(op[1]) !== 0) { pc += val(op[2]); continue; } }
    else if (o === "tgl") {
      const t = pc + val(op[1]);
      if (t >= 0 && t < prog.length) {
        const ins = prog[t];
        if (ins.length === 2) ins[0] = ins[0] === "inc" ? "dec" : "inc";
        else ins[0] = ins[0] === "jnz" ? "cpy" : "jnz";
      }
    }
    pc++;
  }
  return reg.a;
}

console.log(run(7));
console.log(run(12));
