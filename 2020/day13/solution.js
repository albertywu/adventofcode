// Part 1: min wait over buses. Part 2: sieve - extend timestamp by the running lcm until each bus lines up.
const lines = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n");
const t0 = BigInt(lines[0]);
const buses = [];
lines[1].split(",").forEach((b, i) => { if (b !== "x") buses.push([BigInt(i), BigInt(b)]); });
let best = null;
for (const [, b] of buses) {
  const w = (b - (t0 % b)) % b;
  if (best === null || w < best[0]) best = [w, b];
}
console.log(String(best[0] * best[1]));
let t = 0n, step = 1n;
for (const [off, b] of buses) {
  while ((t + off) % b !== 0n) t += step;
  step *= b;
}
console.log(String(t));
