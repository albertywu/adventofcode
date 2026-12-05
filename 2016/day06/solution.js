// Per column, the most common letter (part 1) and least common letter (part 2).
const lines = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean);
let p1 = "", p2 = "";
for (let c = 0; c < lines[0].length; c++) {
  const cnt = {};
  for (const l of lines) cnt[l[c]] = (cnt[l[c]] || 0) + 1;
  const ks = Object.keys(cnt).sort((a, b) => cnt[b] - cnt[a]);
  p1 += ks[0];
  p2 += ks[ks.length - 1];
}
console.log(p1);
console.log(p2);
