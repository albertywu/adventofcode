// Day 8: tiny VM (acc/jmp/nop). Part 1: acc at first repeated instruction. Part 2: flip one jmp/nop so it terminates.
const fs = require("fs");
const prog = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter((l) => l.trim())
  .map((l) => { const [op, a] = l.split(" "); return [op, +a]; });
const run = (p) => {
  let acc = 0, pc = 0;
  const seen = new Set();
  while (pc >= 0 && pc < p.length && !seen.has(pc)) {
    seen.add(pc);
    const [op, a] = p[pc];
    if (op === "acc") { acc += a; pc++; }
    else if (op === "jmp") pc += a;
    else pc++;
  }
  return [acc, pc === p.length];
};
console.log(run(prog)[0]);
const swap = { jmp: "nop", nop: "jmp" };
for (let i = 0; i < prog.length; i++) {
  const [op, a] = prog[i];
  if (!swap[op]) continue;
  const p = prog.slice();
  p[i] = [swap[op], a];
  const [acc, ok] = run(p);
  if (ok) { console.log(acc); break; }
}
