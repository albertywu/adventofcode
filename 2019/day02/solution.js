// Intcode (add/mul/halt); part 2 searches noun/verb in 0..99 for the target output.
const fs = require("fs");
const prog = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split(",").map(Number);

function run(noun, verb) {
  const m = prog.slice();
  m[1] = noun; m[2] = verb;
  let ip = 0;
  while (m[ip] !== 99) {
    const [a, b, c] = [m[ip + 1], m[ip + 2], m[ip + 3]];
    m[c] = m[ip] === 1 ? m[a] + m[b] : m[a] * m[b];
    ip += 4;
  }
  return m[0];
}

console.log(run(12, 2));
for (let n = 0; n < 100; n++)
  for (let v = 0; v < 100; v++)
    if (run(n, v) === 19690720) { console.log(100 * n + v); process.exit(0); }
