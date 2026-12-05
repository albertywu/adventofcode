// Eggnog: DP over (containers used, total liters); part 2 counts those using the fewest containers.
const fs = require("fs");
const sizes = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(l => l.trim()).map(Number);
const N = 150;
const ways = Array.from({ length: sizes.length + 1 }, () => new Array(N + 1).fill(0));
ways[0][0] = 1;
for (const c of sizes)
  for (let k = sizes.length - 1; k >= 0; k--)
    for (let s = N - c; s >= 0; s--) ways[k + 1][s + c] += ways[k][s];
console.log(ways.reduce((a, w) => a + w[N], 0));
console.log(ways.find(w => w[N] > 0)[N]);
