// Emulate both decoders; v2 enumerates all submasks of the floating bits (BigInt for 36-bit values).
const lines = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n");
const mem1 = new Map(), mem2 = new Map();
let ones = 0n, fl = 0n;
for (const line of lines) {
  if (line.startsWith("mask")) {
    const m = line.split(" = ")[1];
    ones = BigInt("0b" + m.replace(/X/g, "0"));
    fl = BigInt("0b" + m.replace(/1/g, "0").replace(/X/g, "1"));
  } else if (line) {
    const [a, v] = line.match(/\d+/g).map(BigInt);
    mem1.set(a, (v & fl) | ones);
    const base = (a | ones) & ~fl;
    let s = fl;
    for (;;) {
      mem2.set(base | s, v);
      if (s === 0n) break;
      s = (s - 1n) & fl;
    }
  }
}
const sum = (m) => { let t = 0n; for (const v of m.values()) t += v; return String(t); };
console.log(sum(mem1));
console.log(sum(mem2));
