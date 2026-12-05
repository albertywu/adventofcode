// Day 13: Intcode arcade. Part 1 counts block tiles drawn; part 2 plays with the paddle chasing the ball.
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

function play(prog, quarters) {
  const vm = new VM(prog);
  if (quarters) vm.m[0] = 2;
  const screen = new Map();
  let score = 0, ball = 0, paddle = 0;
  for (;;) {
    vm.run();
    for (let i = 0; i < vm.out.length; i += 3) {
      const [x, y, t] = vm.out.slice(i, i + 3);
      if (x === -1 && y === 0) score = t;
      else {
        screen.set(x + "," + y, t);
        if (t === 3) paddle = x; else if (t === 4) ball = x;
      }
    }
    vm.out = [];
    if (vm.halted) return [screen, score];
    vm.inp.push(Math.sign(ball - paddle));
  }
}

const prog = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split(",").map(Number);
console.log([...play(prog, false)[0].values()].filter((t) => t === 2).length);
console.log(play(prog, true)[1]);
