// Interpret the register instructions. Part 1: max register at the end; part 2: max value ever held.
const OPS = { ">": (a, b) => a > b, "<": (a, b) => a < b, ">=": (a, b) => a >= b, "<=": (a, b) => a <= b, "==": (a, b) => a === b, "!=": (a, b) => a !== b };
const reg = {};
let peak = 0;
for (const line of require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  const t = line.trim().split(/\s+/);
  if (t.length < 7) continue;
  const [r, op, amt, , c, cmp, val] = t;
  reg[r] ??= 0;
  reg[c] ??= 0;
  if (OPS[cmp](reg[c], +val)) {
    reg[r] += (op === "inc" ? 1 : -1) * +amt;
    peak = Math.max(peak, reg[r]);
  }
}
console.log(Math.max(...Object.values(reg)));
console.log(peak);
