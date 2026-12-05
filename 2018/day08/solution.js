// Recursive parse of the tree: returns [metadata sum, node value] for each node.
const fs = require("fs");
const nums = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean).map(Number);
let pos = 0;
function parse() {
  const nc = nums[pos++], nm = nums[pos++];
  const kids = [];
  let total = 0;
  for (let k = 0; k < nc; k++) {
    const [s, v] = parse();
    total += s;
    kids.push(v);
  }
  let msum = 0, value = 0;
  for (let k = 0; k < nm; k++) {
    const m = nums[pos++];
    msum += m;
    if (nc > 0 && m >= 1 && m <= nc) value += kids[m - 1];
  }
  total += msum;
  return [total, nc === 0 ? msum : value];
}
const [t, v] = parse();
console.log(t);
console.log(v);
