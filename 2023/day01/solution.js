// Day 1: first/last digit per line; part 2 also accepts spelled-out digits (overlaps allowed).
const fs = require("fs");
const W = "one two three four five six seven eight nine".split(" ");
function val(line, words) {
  const ds = [];
  for (let i = 0; i < line.length; i++) {
    if (line[i] >= "0" && line[i] <= "9") ds.push(+line[i]);
    else if (words) W.forEach((w, k) => { if (line.startsWith(w, i)) ds.push(k + 1); });
  }
  return ds.length ? ds[0] * 10 + ds[ds.length - 1] : 0;
}
const lines = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean);
console.log(lines.reduce((a, l) => a + val(l, false), 0));
console.log(lines.reduce((a, l) => a + val(l, true), 0));
