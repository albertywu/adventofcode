// Intcode (opcodes 1-9, parameter modes): run with input 1 for part 1 and 5 for part 2; answer is the last output.
const fs = require("fs");

class Intcode {
  // Intcode computer: run() executes until halt or until it needs input that is not queued.
  constructor(prog) {
    this.mem = prog.slice();
    this.ip = 0;
    this.rel = 0;
    this.inputs = [];
    this.outputs = [];
    this.halted = false;
  }

  addr(n) {
    const mode = Math.floor(this.mem[this.ip] / 10 ** (n + 1)) % 10;
    let a = this.ip + n;
    if (mode === 0) a = this.mem[a];
    else if (mode === 2) a = this.mem[a] + this.rel;
    while (this.mem.length <= a) this.mem.push(0);
    return a;
  }

  run() {
    for (;;) {
      const op = this.mem[this.ip] % 100;
      if (op === 99) { this.halted = true; return; }
      if (op === 1 || op === 2 || op === 7 || op === 8) {
        const a = this.addr(1), b = this.addr(2), c = this.addr(3);
        const x = this.mem[a], y = this.mem[b];
        this.mem[c] = op === 1 ? x + y : op === 2 ? x * y : op === 7 ? +(x < y) : +(x === y);
        this.ip += 4;
      } else if (op === 3) {
        if (this.inputs.length === 0) return;
        this.mem[this.addr(1)] = this.inputs.shift();
        this.ip += 2;
      } else if (op === 4) {
        this.outputs.push(this.mem[this.addr(1)]);
        this.ip += 2;
      } else if (op === 5 || op === 6) {
        const a = this.addr(1), b = this.addr(2);
        if ((this.mem[a] !== 0) === (op === 5)) this.ip = this.mem[b];
        else this.ip += 3;
      } else if (op === 9) {
        this.rel += this.mem[this.addr(1)];
        this.ip += 2;
      } else {
        throw new Error(`bad opcode ${op} at ${this.ip}`);
      }
    }
  }
}

const prog = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split(",").map(Number);

function diagnostic(id) {
  const c = new Intcode(prog);
  c.inputs.push(id);
  c.run();
  if (!c.outputs.slice(0, -1).every((v) => v === 0)) throw new Error("test failed " + c.outputs);
  return c.outputs[c.outputs.length - 1];
}

console.log(diagnostic(1));
console.log(diagnostic(5));
