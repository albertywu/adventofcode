// Greedy: pick the largest possible subsequence of k digits (2 for part 1, 12 for part 2) per bank.
const fs = require("fs");
const lines = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean);
function best(line, k) {
  let out = 0n, start = 0;
  for (let i = 0; i < k; i++) {
    const end = line.length - (k - i - 1);
    let bi = start;
    for (let j = start; j < end; j++) if (line[j] > line[bi]) bi = j;
    out = out * 10n + BigInt(line[bi]);
    start = bi + 1;
  }
  return out;
}
for (const k of [2, 12]) console.log(String(lines.reduce((s, l) => s + best(l, k), 0n)));
