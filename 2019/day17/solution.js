// Day 17: read the camera view for intersections; trace the scaffold path as L/R/n tokens, split it into
// main + A/B/C routines (<= 20 chars each) by DFS, and feed them to the robot (memory[0] = 2).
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
let vm = new VM(prog); vm.run();
const grid = String.fromCharCode(...vm.out).trim().split("\n");
const H = grid.length, W = grid[0].length;
const at = (x, y) => (x >= 0 && x < W && y >= 0 && y < H ? grid[y][x] : ".");

let sum = 0;
for (let y = 0; y < H; y++)
  for (let x = 0; x < W; x++)
    if (at(x, y) === "#" && at(x + 1, y) === "#" && at(x - 1, y) === "#" && at(x, y + 1) === "#" && at(x, y - 1) === "#") sum += x * y;
console.log(sum);

let x = 0, y = 0, dx = 0, dy = 0;
for (let j = 0; j < H; j++)
  for (let i = 0; i < W; i++) {
    const d = { "^": [0, -1], v: [0, 1], "<": [-1, 0], ">": [1, 0] }[grid[j][i]];
    if (d) { x = i; y = j; [dx, dy] = d; }
  }
const tokens = [];
for (;;) {
  let turn = null, ndx = 0, ndy = 0;
  if (at(x + dy, y - dx) === "#") { turn = "L"; ndx = dy; ndy = -dx; }
  else if (at(x - dy, y + dx) === "#") { turn = "R"; ndx = -dy; ndy = dx; }
  else break;
  dx = ndx; dy = ndy;
  let n = 0;
  while (at(x + dx, y + dy) === "#") { x += dx; y += dy; n++; }
  tokens.push(turn, String(n));
}

function compress(i, funcs, seq) {
  if (i === tokens.length) return [seq, funcs];
  if (seq.length >= 10) return null;
  for (let k = 0; k < funcs.length; k++) {
    const f = funcs[k];
    if (f.every((t, j) => tokens[i + j] === t)) {
      const r = compress(i + f.length, funcs, seq + "ABC"[k]);
      if (r) return r;
    }
  }
  if (funcs.length < 3) {
    for (let n = 1; i + n <= tokens.length; n++) {
      const f = tokens.slice(i, i + n);
      if (f.join(",").length > 20) break;
      const r = compress(i + n, [...funcs, f], seq + "ABC"[funcs.length]);
      if (r) return r;
    }
  }
  return null;
}

const [seq, funcs] = compress(0, [], "");
const lines = [[...seq].join(","), ...funcs.map((f) => f.join(",")), "n"];
vm = new VM(prog); vm.m[0] = 2;
for (const c of lines.join("\n") + "\n") vm.inp.push(c.charCodeAt(0));
vm.run();
console.log(vm.out[vm.out.length - 1]);
