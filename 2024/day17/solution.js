// Part 1: interpreter. Part 2: the program consumes A three bits per loop, so build A from the
// most significant octal digit down, keeping candidates whose output equals the program's tail.
const fs = require("fs");
const text = fs.readFileSync(process.argv[2] || "input.txt", "utf8");
const [A0, B0, C0] = [...text.matchAll(/Register [ABC]: (\d+)/g)].map(m => BigInt(m[1]));
const prog = text.match(/Program: ([\d,]+)/)[1].split(",").map(Number);

function run(a, b, c) {
  const out = [];
  let ip = 0;
  while (ip + 1 < prog.length) {
    const op = prog[ip], arg = prog[ip + 1];
    const combo = [0n, 1n, 2n, 3n, a, b, c, 0n][arg];
    ip += 2;
    switch (op) {
      case 0: a >>= combo; break;
      case 1: b ^= BigInt(arg); break;
      case 2: b = combo & 7n; break;
      case 3: if (a !== 0n) ip = arg; break;
      case 4: b ^= c; break;
      case 5: out.push(Number(combo & 7n)); break;
      case 6: b = a >> combo; break;
      case 7: c = a >> combo; break;
    }
  }
  return out;
}

console.log(run(A0, B0, C0).join(","));

function search(a, i) {
  if (i < 0) return a;
  const tail = prog.slice(i).join(",");
  for (let k = 0n; k < 8n; k++) {
    const cand = a * 8n + k;
    if (cand !== 0n && run(cand, B0, C0).join(",") === tail) {
      const r = search(cand, i - 1);
      if (r !== null) return r;
    }
  }
  return null;
}
const res = search(0n, prog.length - 1);
console.log(res === null ? "-1" : res.toString());
