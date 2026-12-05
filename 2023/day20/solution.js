// Day 20: simulate pulses. Part 2: rx is fed by one conjunction; each of its inputs goes high on a fixed cycle, so answer = LCM of those first-high press counts.
const fs = require("fs");
const mods = {}, kind = {}, inputs = {};
for (const line of fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n")) {
  let [name, outs] = line.split(" -> ");
  const t = "%&".includes(name[0]) ? name[0] : "b";
  name = name.replace(/^[%&]/, "");
  mods[name] = outs.split(", ");
  kind[name] = t;
}
for (const n in kind) inputs[n] = inputs[n] || [];
for (const n in mods) for (const o of mods[n]) (inputs[o] = inputs[o] || []).push(n);

function run(presses, watch = new Set()) {
  const state = {}, mem = {};
  for (const n in kind) {
    if (kind[n] === "%") state[n] = false;
    if (kind[n] === "&") { mem[n] = {}; for (const i of inputs[n]) mem[n][i] = false; }
  }
  const counts = [0, 0], first = {};
  for (let press = 1; press <= presses; press++) {
    const q = [["button", "broadcaster", false]];
    for (let h = 0; h < q.length; h++) {
      const [src, dst, high] = q[h];
      counts[high ? 1 : 0]++;
      if (high && watch.has(src) && !(src in first)) first[src] = press;
      const t = kind[dst];
      let out;
      if (t === "b") out = high;
      else if (t === "%") { if (high) continue; state[dst] = !state[dst]; out = state[dst]; }
      else if (t === "&") { mem[dst][src] = high; out = !Object.values(mem[dst]).every(Boolean); }
      else continue;
      for (const o of mods[dst]) q.push([dst, o, out]);
    }
  }
  return [counts, first];
}
const gcd = (a, b) => (b === 0n ? a : gcd(b, a % b));
console.log(run(1000)[0][0] * run(1000)[0][1]);
const watch = new Set(inputs[inputs["rx"][0]]);
const first = run(100000, watch)[1];
let l = 1n;
for (const v of Object.values(first)) l = (l * BigInt(v)) / gcd(l, BigInt(v));
console.log(String(l));
