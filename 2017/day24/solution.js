// DFS over all bridges; part 1 = max strength, part 2 = max (length, strength).
const fs = require("fs");
const path = process.argv[2] || "input.txt";
const comps = fs.readFileSync(path, "utf8").split("\n").filter((l) => l.trim()).map((l) => l.trim().split("/").map(Number));
const used = new Array(comps.length).fill(false);
let best1 = 0, bestLen = 0, bestStr = 0;

function dfs(port, strength, length) {
  if (strength > best1) best1 = strength;
  if (length > bestLen || (length === bestLen && strength > bestStr)) { bestLen = length; bestStr = strength; }
  for (let i = 0; i < comps.length; i++) {
    const [a, b] = comps[i];
    if (!used[i] && (a === port || b === port)) {
      used[i] = true;
      dfs(a === port ? b : a, strength + a + b, length + 1);
      used[i] = false;
    }
  }
}
dfs(0, 0, 0);
console.log(best1);
console.log(bestStr);
