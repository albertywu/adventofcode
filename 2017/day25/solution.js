// Parse the blueprint, simulate the Turing machine on a flat byte tape, count the ones.
const fs = require("fs");
const text = fs.readFileSync(process.argv[2] || "input.txt", "utf8");
const start = text.match(/Begin in state (\w)/)[1];
const steps = Number(text.match(/after (\d+) steps/)[1]);
const rules = {};
for (const [, st, body] of text.matchAll(/In state (\w):([\s\S]*?)(?=In state|$)/g)) {
  for (const m of body.matchAll(/current value is (\d):\s*- Write the value (\d)\.\s*- Move one slot to the (\w+)\.\s*- Continue with state (\w)/g)) {
    rules[st + m[1]] = [Number(m[2]), m[3] === "right" ? 1 : -1, m[4]];
  }
}
const tape = new Uint8Array(2 * steps + 3);
let pos = steps + 1, st = start;
for (let i = 0; i < steps; i++) {
  const [w, d, nx] = rules[st + tape[pos]];
  tape[pos] = w;
  pos += d;
  st = nx;
}
let ones = 0;
for (const v of tape) ones += v;
console.log(ones);
console.log("*");
