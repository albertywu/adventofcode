// The program is 14 near-identical blocks: "div z 1" blocks push (digit index, add-y constant), "div z 26" blocks pop
// and force digit[j] = digit[i] + push_const + check_const. Solve each pair independently for max and min.
const fs = require("fs");
const lines = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n");
const stack = [], hi = new Array(14).fill(0), lo = new Array(14).fill(0);
for (let k = 0; k < 14; k++) {
  const [div, check, c] = [4, 5, 15].map((n) => Number(lines[18 * k + n].split(" ")[2]));
  if (div === 1) { stack.push([k, c]); continue; }
  const [i, pc] = stack.pop();
  const d = pc + check; // digit[k] = digit[i] + d
  hi[i] = Math.min(9, 9 - d); hi[k] = hi[i] + d;
  lo[i] = Math.max(1, 1 - d); lo[k] = lo[i] + d;
}
console.log(hi.join(""));
console.log(lo.join(""));
