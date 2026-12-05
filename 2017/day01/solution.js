// Sum digits equal to the digit `step` ahead (circular): step 1 for part 1, len/2 for part 2.
const fs = require("fs");
const s = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim();
const n = s.length;
const solve = (step) => {
  let t = 0;
  for (let i = 0; i < n; i++) if (s[i] === s[(i + step) % n]) t += +s[i];
  return t;
};
console.log(solve(1));
console.log(solve(n / 2));
