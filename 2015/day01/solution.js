// Day 1: track floor with +1/-1 per paren; part 2 = first index where floor hits -1.
const s = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim();
let floor = 0, first = 0;
for (let i = 0; i < s.length; i++) {
  floor += s[i] === "(" ? 1 : -1;
  if (floor === -1 && !first) first = i + 1;
}
console.log(floor);
console.log(first);
