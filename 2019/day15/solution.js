// Day 15: BFS over the maze, cloning the Intcode VM per frontier cell; part 2 floods from the oxygen system.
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

const DIRS = [[1, 0, -1], [2, 0, 1], [3, -1, 0], [4, 1, 0]];
const prog = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split(",").map(Number);
const key = (x, y) => x + "," + y;
const dist = new Map([[key(0, 0), 0]]), open = new Map([[key(0, 0), [0, 0]]]);
let oxygen = null;
const queue = [[0, 0, new VM(prog)]];
for (let h = 0; h < queue.length; h++) {
  const [x, y, vm] = queue[h];
  for (const [cmd, dx, dy] of DIRS) {
    const nx = x + dx, ny = y + dy, k = key(nx, ny);
    if (dist.has(k)) continue;
    const v = vm.clone(); v.inp.push(cmd); v.out = []; v.run();
    const r = v.out[0];
    if (r === 0) { dist.set(k, -1); continue; }
    dist.set(k, dist.get(key(x, y)) + 1); open.set(k, [nx, ny]);
    if (r === 2) oxygen = [nx, ny];
    queue.push([nx, ny, v]);
  }
}
console.log(dist.get(key(...oxygen)));

const seen = new Map([[key(...oxygen), 0]]);
const q = [oxygen];
let best = 0;
for (let h = 0; h < q.length; h++) {
  const [x, y] = q[h], d = seen.get(key(x, y));
  best = Math.max(best, d);
  for (const [, dx, dy] of DIRS) {
    const k = key(x + dx, y + dy);
    if (open.has(k) && !seen.has(k)) { seen.set(k, d + 1); q.push([x + dx, y + dy]); }
  }
}
console.log(best);
