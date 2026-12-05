// Straightforward assembunny interpreter; part 2 starts with register c = 1.
const fs = require("fs");
const prog = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n").map((l) => l.split(" "));
function run(c0) {
  const r = { a: 0, b: 0, c: c0, d: 0 };
  const val = (x) => (x in r ? r[x] : parseInt(x));
  let pc = 0;
  while (pc >= 0 && pc < prog.length) {
    const [op, x, y] = prog[pc];
    if (op === "cpy") r[y] = val(x);
    else if (op === "inc") r[x]++;
    else if (op === "dec") r[x]--;
    else if (op === "jnz" && val(x) !== 0) { pc += val(y); continue; }
    pc++;
  }
  return r.a;
}
console.log(run(0));
console.log(run(1));
