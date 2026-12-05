// Day 1: product of the three most / least common IDs.
const fs = require("fs");
const ids = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean);
const counts = new Map();
for (const id of ids) counts.set(id, (counts.get(id) || 0) + 1);
const byFreq = [...counts].sort((a, b) => a[1] - b[1]);
const prod = (items) => items.slice(0, 3).reduce((p, [id]) => p * BigInt(id), 1n);
console.log(String(prod([...byFreq].reverse())));
console.log(String(prod(byFreq)));
