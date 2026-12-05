// First position where the last N characters are all distinct (N=4 then 14); answer is the 1-based end index.
const fs = require("fs");
const s = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim();
function find(n) {
  for (let i = n; i <= s.length; i++) if (new Set(s.slice(i - n, i)).size === n) return i;
}
console.log(find(4));
console.log(find(14));
