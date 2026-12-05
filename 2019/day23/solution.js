// Day 23: 50 Intcode NICs stepped round-robin (-1 when a NIC has no input). Packets to 255 go to the NAT;
// when a whole round has no traffic the network is idle and the NAT resends its last packet to address 0.
const fs = require("fs");
// Intcode VM: run() executes until halt or until input is needed.
class VM {
  constructor(prog) { this.m = prog.slice(); this.ip = 0; this.rb = 0; this.inp = []; this.out = []; this.halted = false; }
  clone() { const v = new VM(this.m); v.ip = this.ip; v.rb = this.rb; v.inp = this.inp.slice(); v.out = this.out.slice(); v.halted = this.halted; return v; }
  rd(a) { const x = this.m[a]; return x === undefined ? 0 : x; }
  wr(a, v) { while (this.m.length <= a) this.m.push(0); this.m[a] = v; }
  addr(i) {
    const mode = Math.floor(this.rd(this.ip) / 10 ** (i + 1)) % 10, v = this.rd(this.ip + i);
    return mode === 0 ? v : mode === 1 ? this.ip + i : this.rb + v;
  }
  run() {
    for (;;) {
      const op = this.rd(this.ip) % 100;
      switch (op) {
        case 99: this.halted = true; return;
        case 1: this.wr(this.addr(3), this.rd(this.addr(1)) + this.rd(this.addr(2))); this.ip += 4; break;
        case 2: this.wr(this.addr(3), this.rd(this.addr(1)) * this.rd(this.addr(2))); this.ip += 4; break;
        case 3:
          if (this.inp.length === 0) return;
          this.wr(this.addr(1), this.inp.shift()); this.ip += 2; break;
        case 4: this.out.push(this.rd(this.addr(1))); this.ip += 2; break;
        case 5: this.ip = this.rd(this.addr(1)) !== 0 ? this.rd(this.addr(2)) : this.ip + 3; break;
        case 6: this.ip = this.rd(this.addr(1)) === 0 ? this.rd(this.addr(2)) : this.ip + 3; break;
        case 7: this.wr(this.addr(3), this.rd(this.addr(1)) < this.rd(this.addr(2)) ? 1 : 0); this.ip += 4; break;
        case 8: this.wr(this.addr(3), this.rd(this.addr(1)) === this.rd(this.addr(2)) ? 1 : 0); this.ip += 4; break;
        case 9: this.rb += this.rd(this.addr(1)); this.ip += 2; break;
        default: throw new Error("bad opcode " + op + " at " + this.ip);
      }
    }
  }
}

const prog = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split(",").map(Number);
const nics = Array.from({ length: 50 }, (_, i) => { const v = new VM(prog); v.inp.push(i); return v; });
let nat = null, first = null, lastSent = null;
for (;;) {
  let active = false;
  for (const n of nics) {
    const hadInput = n.inp.length > 0;
    if (!hadInput) n.inp.push(-1);
    n.run();
    if (hadInput || n.out.length) active = true;
    for (let j = 0; j < n.out.length; j += 3) {
      const [dest, x, y] = n.out.slice(j, j + 3);
      if (dest === 255) {
        nat = [x, y];
        if (first === null) { first = y; console.log(first); }
      } else nics[dest].inp.push(x, y);
    }
    n.out = [];
  }
  if (!active && nat) {
    if (nat[1] === lastSent) { console.log(nat[1]); break; }
    lastSent = nat[1];
    nics[0].inp.push(...nat);
  }
}
