// BFS over states canonicalised as (elevator, sorted (generator floor, chip floor) pairs), since elements are interchangeable.
const fs = require("fs");
const floors = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n");
const gen = new Map(), chip = new Map();
floors.forEach((line, f) => {
  for (const m of line.matchAll(/(\w+) generator/g)) gen.set(m[1], f);
  for (const m of line.matchAll(/(\w+)-compatible microchip/g)) chip.set(m[1], f);
});

function solve(pairs) {
  const n = pairs.length;
  const key = (e, codes) => e + ":" + codes.sort((a, b) => a - b).join(",");
  const startCodes = pairs.map(([g, c]) => g * 4 + c);
  const goalKey = key(3, new Array(n).fill(15));
  const seen = new Set([key(0, startCodes.slice())]);
  let level = [[0, startCodes.slice()]];
  for (let d = 0; level.length; d++) {
    const next = [];
    for (const [e, codes] of level) {
      if (key(e, codes.slice()) === goalKey) return d;
      const flat = codes.flatMap((c) => [c >> 2, c & 3]);
      const here = [];
      flat.forEach((f, i) => { if (f === e) here.push(i); });
      const moves = here.map((i) => [i]);
      for (let a = 0; a < here.length; a++) for (let b = a + 1; b < here.length; b++) moves.push([here[a], here[b]]);
      for (const ne of [e - 1, e + 1]) {
        if (ne < 0 || ne > 3) continue;
        for (const m of moves) {
          const nf = flat.slice();
          for (const i of m) nf[i] = ne;
          const nc = [];
          for (let k = 0; k < nf.length; k += 2) nc.push(nf[k] * 4 + nf[k + 1]);
          const gens = new Set(nc.map((c) => c >> 2));
          if (nc.some((c) => (c >> 2) !== (c & 3) && gens.has(c & 3))) continue;
          const k = key(ne, nc);
          if (!seen.has(k)) { seen.add(k); next.push([ne, nc]); }
        }
      }
    }
    level = next;
  }
}
const base = [...gen.keys()].map((e) => [gen.get(e), chip.get(e)]);
console.log(solve(base));
console.log(solve([...base, [0, 0], [0, 0]]));
