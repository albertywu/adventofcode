// Single-pass state machine. Part 1: sum of group depths; part 2: non-cancelled characters inside garbage.
const s = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").trim();
let depth = 0, score = 0, garbage = 0, inGarbage = false, skip = false;
for (const ch of s) {
  if (skip) skip = false;
  else if (ch === "!") skip = true;
  else if (inGarbage) {
    if (ch === ">") inGarbage = false;
    else garbage++;
  } else if (ch === "<") inGarbage = true;
  else if (ch === "{") score += ++depth;
  else if (ch === "}") depth--;
}
console.log(score);
console.log(garbage);
