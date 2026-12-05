// Day 7: memoized recursive evaluation of the wire graph; part 2 overrides wire b with part 1's a.
const rules = {};
for (const line of require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  if (!line.trim()) continue;
  const [expr, out] = line.trim().split(" -> ");
  rules[out] = expr.split(" ");
}

function solve(overrides) {
  const cache = { ...overrides };
  const val = (x) => {
    if (/^\d+$/.test(x)) return Number(x);
    if (x in cache) return cache[x];
    const t = rules[x];
    let r;
    if (t.length === 1) r = val(t[0]);
    else if (t.length === 2) r = ~val(t[1]) & 0xffff;
    else {
      const a = val(t[0]), b = val(t[2]);
      if (t[1] === "AND") r = a & b;
      else if (t[1] === "OR") r = a | b;
      else if (t[1] === "LSHIFT") r = (a << b) & 0xffff;
      else r = a >> b;
    }
    cache[x] = r;
    return r;
  };
  return val("a");
}

const a = solve({});
console.log(a);
console.log(solve({ b: a }));
