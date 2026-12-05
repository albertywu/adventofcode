// Assembunny interpreter with out; try a = 1, 2, ... and accept the first whose output alternates 0,1 until a machine state repeats.
const fs = require("fs");
const path = process.argv[2] || "input.txt";
const prog = fs.readFileSync(path, "utf8").trim().split("\n").map((l) => l.split(" "));

function signalOk(a) {
  const reg = { a, b: 0, c: 0, d: 0 };
  const val = (x) => (x in reg ? reg[x] : parseInt(x, 10));
  let pc = 0, expect = 0;
  const seen = new Set();
  while (pc >= 0 && pc < prog.length) {
    const op = prog[pc];
    const o = op[0];
    if (o === "cpy") { if (op[2] in reg) reg[op[2]] = val(op[1]); }
    else if (o === "inc") reg[op[1]]++;
    else if (o === "dec") reg[op[1]]--;
    else if (o === "jnz") { if (val(op[1]) !== 0) { pc += val(op[2]); continue; } }
    else if (o === "out") {
      if (val(op[1]) !== expect) return false;
      expect ^= 1;
      const state = [pc, reg.a, reg.b, reg.c, reg.d].join();
      if (seen.has(state)) return true; // same state again: the pattern repeats forever
      seen.add(state);
    }
    pc++;
  }
  return false;
}

let a = 1;
while (!signalOk(a)) a++;
console.log(a);
console.log("*");
