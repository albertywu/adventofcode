// DP over prefixes: ways[i] = number of ways to tile design[:i]; part 1 counts ways > 0, part 2 sums ways.
const fs = require("fs");
const [head, body] = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n\n");
const towels = head.split(", ");
const designs = body.split("\n");

function ways(design) {
  const w = new Array(design.length + 1).fill(0);
  w[0] = 1;
  for (let i = 1; i <= design.length; i++) {
    for (const t of towels) {
      if (t.length <= i && design.startsWith(t, i - t.length)) w[i] += w[i - t.length];
    }
  }
  return w[design.length];
}

let p1 = 0, p2 = 0;
for (const d of designs) {
  const c = ways(d);
  if (c > 0) p1++;
  p2 += c;
}
console.log(p1);
console.log(p2);
