// Stack-based reaction (adjacent same letter, opposite case). Part 2: try removing each letter type.
const fs = require("fs");
const s = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim();

function react(units, skip) {
  const st = [];
  for (const c of units) {
    if (c.toLowerCase() === skip) continue;
    const top = st[st.length - 1];
    if (top !== undefined && top !== c && top.toLowerCase() === c.toLowerCase()) st.pop();
    else st.push(c);
  }
  return st.length;
}

console.log(react(s, ""));
let best = Infinity;
for (const t of "abcdefghijklmnopqrstuvwxyz") best = Math.min(best, react(s, t));
console.log(best);
