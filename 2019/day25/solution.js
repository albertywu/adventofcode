// Day 25: text adventure on Intcode. DFS-explore the ship picking up every safe item, walk to the Security
// Checkpoint, then try item subsets (Gray-code order, one drop/take per step) until the floor lets us through.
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
const BAD = new Set(["infinite loop", "giant electromagnet", "molten lava", "escape pod", "photons"]);
const OPPOSITE = { north: "south", south: "north", east: "west", west: "east" };
const vm = new VM(prog);

function send(cmd) {
  if (cmd !== undefined) for (const c of cmd + "\n") vm.inp.push(c.charCodeAt(0));
  vm.run();
  const text = String.fromCharCode(...vm.out);
  vm.out = [];
  return text;
}

function parse(text) {
  let name = "", doors = [], items = [], mode = null;
  for (const line of text.split("\n")) {
    if (line.startsWith("== ") && line.endsWith(" ==")) { name = line.slice(3, -3); doors = []; items = []; mode = null; }
    else if (line === "Doors here lead:") mode = doors;
    else if (line === "Items here:") mode = items;
    else if (line === "") mode = null;
    else if (line.startsWith("- ") && mode) mode.push(line.slice(2));
  }
  return [name, doors, items];
}

const inventory = new Set(), visited = new Set();
let checkpointPath = null, exitDir = null;

function explore(text, path, cameFrom) {
  const [name, doors, items] = parse(text);
  visited.add(name);
  if (name === "Security Checkpoint") {
    checkpointPath = [...path];
    exitDir = doors.find((d) => d !== cameFrom);
    return;
  }
  for (const item of items) if (!BAD.has(item)) { send("take " + item); inventory.add(item); }
  for (const d of doors) {
    if (d === cameFrom) continue;
    const nxt = send(d), nextName = parse(nxt)[0];
    if (!visited.has(nextName) || nextName === "Security Checkpoint") explore(nxt, [...path, d], OPPOSITE[d]);
    send(OPPOSITE[d]);
  }
}

explore(send(), [], null);
for (const d of checkpointPath) send(d);

const items = [...inventory].sort();
let held = new Set(items), code = null;
for (let i = 0; i < 2 ** items.length && code === null; i++) {
  const gray = i ^ (i >> 1);
  const want = new Set(items.filter((_, j) => (gray >> j) & 1));
  for (const it of held) if (!want.has(it)) send("drop " + it);
  for (const it of want) if (!held.has(it)) send("take " + it);
  held = want;
  const m = send(exitDir).match(/typing (\d+) on the keypad/);
  if (m) code = m[1];
}
console.log(code);
console.log("*");
