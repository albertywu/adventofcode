// Snailfish numbers as a flat list of [value, depth]; explode/split act on the list, magnitude collapses deepest pairs.
const fs = require("fs");

function parse(line) {
  const out = [];
  let depth = 0;
  for (const c of line) {
    if (c === "[") depth++;
    else if (c === "]") depth--;
    else if (c >= "0" && c <= "9") out.push([Number(c), depth]);
  }
  return out;
}

function reduce(n) {
  for (;;) {
    let done = true;
    for (let i = 0; i < n.length; i++) {
      const [v, d] = n[i];
      if (d > 4) {
        if (i > 0) n[i - 1][0] += v;
        if (i + 2 < n.length) n[i + 2][0] += n[i + 1][0];
        n.splice(i, 2, [0, d - 1]);
        done = false;
        break;
      }
    }
    if (!done) continue;
    for (let i = 0; i < n.length; i++) {
      const [v, d] = n[i];
      if (v >= 10) {
        n.splice(i, 1, [Math.floor(v / 2), d + 1], [v - Math.floor(v / 2), d + 1]);
        done = false;
        break;
      }
    }
    if (done) return n;
  }
}

const add = (a, b) => reduce([...a, ...b].map(([v, d]) => [v, d + 1]));

function magnitude(num) {
  const n = num.map((x) => [...x]);
  while (n.length > 1) {
    for (let i = 0; i + 1 < n.length; i++) {
      if (n[i][1] === n[i + 1][1]) {
        n.splice(i, 2, [3 * n[i][0] + 2 * n[i + 1][0], n[i][1] - 1]);
        break;
      }
    }
  }
  return n[0][0];
}

const nums = fs.readFileSync(process.argv[2] || "input.txt", "utf8").trim().split("\n").map(parse);
let total = nums[0];
for (const x of nums.slice(1)) total = add(total, x);
console.log(magnitude(total));
let best = 0;
for (let i = 0; i < nums.length; i++)
  for (let j = 0; j < nums.length; j++) if (i !== j) best = Math.max(best, magnitude(add(nums[i], nums[j])));
console.log(best);
