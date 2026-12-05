// Straightforward interpreter for the two-register machine; part 2 starts with a=1. Prints register b.
const prog = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n").map(l => l.replace(",", "").split(/\s+/));
function run(a) {
  const r = { a, b: 0 };
  let pc = 0;
  while (pc >= 0 && pc < prog.length) {
    const [op, x, y] = prog[pc];
    let off = 1;
    if (op === "hlf") r[x] = Math.floor(r[x] / 2);
    else if (op === "tpl") r[x] *= 3;
    else if (op === "inc") r[x]++;
    else if (op === "jmp") off = parseInt(x);
    else if (op === "jie") { if (r[x] % 2 === 0) off = parseInt(y); }
    else if (op === "jio") { if (r[x] === 1) off = parseInt(y); }
    pc += off;
  }
  return r.b;
}
console.log(run(0));
console.log(run(1));
