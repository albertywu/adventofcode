// Every instruction is a linear equation (per axis) between location coordinates:
//   X is at a,b -> X = a;  Y is +dx,+dy from X -> Y - X = dx;  Z is between X and Y -> 2Z - X - Y = 0.
// Names can be described more than once, so the system is solved jointly: sparse
// Gauss-Jordan elimination modulo a prime. A location is known when its pivot row has
// no free variables left; answers are small integers, mapped back as signed values.
const fs = require("fs");

const P = 2147483647; // 2^31 - 1
const mod = (a) => ((a % P) + P) % P;
// a*b mod P without overflowing 2^53: split b into 16-bit halves.
const mul = (a, b) => ((((a * Math.floor(b / 65536)) % P) * 65536) % P + a * (b % 65536)) % P;
function inverse(a) {
  let r = 1, e = P - 2;
  while (e > 0) {
    if (e & 1) r = mul(r, a);
    a = mul(a, a);
    e = Math.floor(e / 2);
  }
  return r;
}

function parse(path) {
  const ids = new Map();
  const id = (n) => { if (!ids.has(n)) ids.set(n, ids.size); return ids.get(n); };
  const eqs = [];
  for (const line of fs.readFileSync(path, "utf8").split("\n")) {
    if (!line.trim()) continue;
    let m;
    if ((m = line.match(/^(\w+) is at (-?\d+),(-?\d+)$/))) {
      eqs.push([new Map([[id(m[1]), 1]]), [+m[2], +m[3]]]);
    } else if ((m = line.match(/^(\w+) is ([+-]\d+),([+-]\d+) from (\w+)$/))) {
      eqs.push([new Map([[id(m[1]), 1], [id(m[4]), -1]]), [+m[2], +m[3]]]);
    } else if ((m = line.match(/^(\w+) is between (\w+) and (\w+)$/))) {
      const row = new Map([[id(m[1]), 2]]);
      for (const n of [m[2], m[3]]) row.set(id(n), (row.get(id(n)) || 0) - 1);
      for (const [k, v] of row) if (v === 0) row.delete(k);
      eqs.push([row, [0, 0]]);
    } else throw new Error("bad line: " + line);
  }
  return [ids, eqs];
}

// row -= c * other (both var -> coef maps, mod P)
function subScaled(row, c, other) {
  for (const [k, b] of other) {
    const nv = mod((row.get(k) || 0) - mul(c, b));
    if (nv) row.set(k, nv); else row.delete(k);
  }
}

// Known coordinates on one axis: var id -> value.
function solve(eqs, axis) {
  const piv = new Map(); // pivot var -> [row without pivot, rhs]
  for (const [coefs, rhs] of eqs) {
    const row = new Map([...coefs].map(([k, v]) => [k, mod(v)]));
    let r = mod(rhs[axis]);
    for (const v of [...row.keys()].filter((v) => piv.has(v))) {
      const c = row.get(v);
      row.delete(v);
      const [prow, prhs] = piv.get(v);
      subScaled(row, c, prow);
      r = mod(r - mul(c, prhs));
    }
    if (row.size === 0) continue; // redundant (consistent) equation
    const p = Math.min(...row.keys());
    const inv = inverse(row.get(p));
    row.delete(p);
    for (const [k, v] of row) row.set(k, mul(v, inv));
    r = mul(r, inv);
    for (const [v, entry] of piv) {
      const c = entry[0].get(p);
      if (c) {
        entry[0].delete(p);
        subScaled(entry[0], c, row);
        entry[1] = mod(entry[1] - mul(c, r));
      }
    }
    piv.set(p, [row, r]);
  }
  const known = new Map();
  for (const [v, [row, r]] of piv) if (row.size === 0) known.set(v, r > P / 2 ? r - P : r);
  return known;
}

const [ids, eqs] = parse(process.argv[2] || "input.txt");
const xs = solve(eqs, 0), ys = solve(eqs, 1);
const where = (n) => {
  const v = ids.get(n);
  return xs.has(v) && ys.has(v) ? `${xs.get(v)},${ys.get(v)}` : "unknown";
};
console.log(where("SHOVEL"));
console.log(where("X"));
