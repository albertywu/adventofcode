// Day 10: iterate look-and-say 40 and 50 times with a run-length scan.
let s = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim();
const lengths = {};
for (let step = 1; step <= 50; step++) {
  const out = [];
  for (let i = 0; i < s.length; ) {
    let j = i;
    while (j < s.length && s[j] === s[i]) j++;
    out.push(j - i, s[i]);
    i = j;
  }
  s = out.join("");
  lengths[step] = s.length;
}
console.log(lengths[40]);
console.log(lengths[50]);
