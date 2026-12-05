// Day 12: count arrangements per row with a memoized DP over (position, group index).
// Part 2 unfolds each row five times (joined by '?'). Counts fit in doubles (< 2^53).
const fs = require("fs");

function count(s, groups) {
  const n = s.length, m = groups.length;
  const memo = new Map();
  const f = (i, j) => {
    if (i >= n) return j === m ? 1 : 0;
    const key = i * 1000 + j;
    if (memo.has(key)) return memo.get(key);
    let res = 0;
    if (s[i] !== "#") res += f(i + 1, j);
    if (s[i] !== "." && j < m) {
      const g = groups[j];
      if (i + g <= n && !s.slice(i, i + g).includes(".") && (i + g === n || s[i + g] !== "#"))
        res += f(i + g + 1, j + 1);
    }
    memo.set(key, res);
    return res;
  };
  return f(0, 0);
}

let p1 = 0, p2 = 0;
for (const line of fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n")) {
  if (!line.trim()) continue;
  const [s, g] = line.split(" ");
  const groups = g.split(",").map(Number);
  p1 += count(s, groups);
  p2 += count(Array(5).fill(s).join("?"), [].concat(...Array(5).fill(groups)));
}
console.log(p1);
console.log(p2);
