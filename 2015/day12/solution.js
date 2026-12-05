// Day 12: part 1 sums every integer via regex; part 2 walks the parsed JSON, skipping objects with a "red" value.
const text = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8");

function total(x) {
  if (typeof x === "number") return x;
  if (Array.isArray(x)) return x.reduce((s, v) => s + total(v), 0);
  if (x && typeof x === "object") {
    const vals = Object.values(x);
    return vals.includes("red") ? 0 : vals.reduce((s, v) => s + total(v), 0);
  }
  return 0;
}

console.log((text.match(/-?\d+/g) || []).reduce((s, n) => s + Number(n), 0));
console.log(total(JSON.parse(text)));
