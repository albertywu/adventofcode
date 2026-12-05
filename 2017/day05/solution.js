// Simulate the jump maze. Part 1: offset always +1 after a jump; part 2: -1 if offset >= 3 else +1.
const base = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")
  .filter((l) => l.trim()).map(Number);
function run(strange) {
  const j = Int32Array.from(base);
  let pc = 0, steps = 0;
  while (pc >= 0 && pc < j.length) {
    const o = j[pc];
    j[pc] += strange && o >= 3 ? -1 : 1;
    pc += o;
    steps++;
  }
  return steps;
}
console.log(run(false));
console.log(run(true));
