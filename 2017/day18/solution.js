// Part 1: run one program until the first non-zero rcv. Part 2: run two programs (p = 0/1) with message queues until both block.
const fs = require("fs");
const prog = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(l => l.trim()).map(l => l.split(" "));

class Prog {
  constructor(pid) { this.reg = { p: pid }; this.pc = 0; this.q = []; this.qi = 0; this.sent = 0; }
  val(s) { return /^[a-z]$/.test(s) ? (this.reg[s] || 0) : Number(s); }
  // Runs until blocked/terminated; in part-1 mode returns the recovered frequency.
  run(out, part1) {
    let last = null;
    while (this.pc >= 0 && this.pc < prog.length) {
      const [op, x, y] = prog[this.pc];
      if (op === "snd") { last = this.val(x); out.push(last); this.sent++; }
      else if (op === "set") this.reg[x] = this.val(y);
      else if (op === "add") this.reg[x] = this.val(x) + this.val(y);
      else if (op === "mul") this.reg[x] = this.val(x) * this.val(y);
      else if (op === "mod") this.reg[x] = this.val(x) % this.val(y);
      else if (op === "rcv") {
        if (part1) { if (this.val(x) !== 0) return last; }
        else if (this.qi < this.q.length) this.reg[x] = this.q[this.qi++];
        else return null;
      } else if (op === "jgz" && this.val(x) > 0) { this.pc += this.val(y); continue; }
      this.pc++;
    }
    return null;
  }
}

console.log(String(new Prog(0).run([], true)));
const p0 = new Prog(0), p1 = new Prog(1);
for (;;) {
  const n0 = p0.sent, n1 = p1.sent;
  p0.run(p1.q, false);
  p1.run(p0.q, false);
  if (p0.sent === n0 && p1.sent === n1) break;
}
console.log(p1.sent);
