// Pipes: connected components via DFS. p1 = size of component of program 0, p2 = number of components.
const fs = require("fs");
const g = new Map();
for (const line of fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  const nums = (line.match(/\d+/g) || []).map(Number);
  if (nums.length) g.set(nums[0], nums.slice(1));
}
const seen = new Set();
function comp(s) {
  const st = [s]; seen.add(s); let n = 0;
  while (st.length) {
    const x = st.pop(); n++;
    for (const y of g.get(x)) if (!seen.has(y)) { seen.add(y); st.push(y); }
  }
  return n;
}
console.log(comp(0));
let groups = 1;
for (const k of g.keys()) if (!seen.has(k)) { comp(k); groups++; }
console.log(groups);
