// Part 1: count outputs of length 2,3,4,7 (digits 1,7,4,8). Part 2: a digit is identified by the sum, over its
// segments, of how often each segment appears among the 10 patterns (this score is unique per digit).
const STD = ["abcefg", "cf", "acdeg", "acdfg", "bcdf", "abdfg", "abdefg", "acf", "abcdefg", "abcdfg"];
const LETTERS = "abcdefg".split("");
const stdFreq = {};
for (const c of LETTERS) stdFreq[c] = STD.filter((s) => s.includes(c)).length;
const score = {};
STD.forEach((s, d) => { score[[...s].reduce((a, c) => a + stdFreq[c], 0)] = d; });
let p1 = 0, p2 = 0;
for (const l of require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  if (!l.includes("|")) continue;
  const [pats, outs] = l.split("|").map((p) => p.trim().split(/\s+/));
  p1 += outs.filter((o) => [2, 3, 4, 7].includes(o.length)).length;
  const freq = {};
  for (const c of LETTERS) freq[c] = pats.filter((p) => p.includes(c)).length;
  let v = 0;
  for (const o of outs) v = v * 10 + score[[...o].reduce((a, c) => a + freq[c], 0)];
  p2 += v;
}
console.log(p1);
console.log(p2);
