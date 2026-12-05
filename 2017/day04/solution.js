// Part 1: lines with no repeated word. Part 2: no two words that are anagrams (compare sorted letters).
const lines = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")
  .filter((l) => l.trim()).map((l) => l.trim().split(/\s+/));
const ok = (w) => new Set(w).size === w.length;
console.log(lines.filter(ok).length);
console.log(lines.filter((w) => ok(w.map((x) => [...x].sort().join("")))).length);
