// Smallest group size first, minimise product among sum-matching combos, requiring the rest to split into the other groups.
const fs = require("fs");
const w = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean).map(Number);

function canSplit(items, groups, target) {
  if (groups === 1) return true;
  const used = new Array(items.length).fill(false);
  const go = (i, s) => {
    if (s === target) return canSplit(items.filter((_, j) => !used[j]), groups - 1, target);
    if (s > target || i === items.length) return false;
    used[i] = true;
    if (go(i + 1, s + items[i])) { used[i] = false; return true; }
    used[i] = false;
    return go(i + 1, s);
  };
  return go(0, 0);
}

function solve(groups) {
  const target = w.reduce((a, b) => a + b, 0) / groups;
  for (let k = 1; k <= w.length; k++) {
    let best = null;
    const pick = new Array(w.length).fill(false);
    const rec = (i, left, sum, qe) => {
      if (sum > target) return;
      if (left === 0) {
        if (sum !== target || (best !== null && qe >= best)) return;
        if (canSplit(w.filter((_, j) => !pick[j]), groups - 1, target)) best = qe;
        return;
      }
      if (w.length - i < left) return;
      pick[i] = true;
      rec(i + 1, left - 1, sum + w[i], qe * BigInt(w[i]));
      pick[i] = false;
      rec(i + 1, left, sum, qe);
    };
    rec(0, k, 0, 1n);
    if (best !== null) return best;
  }
}
console.log(solve(3).toString());
console.log(solve(4).toString());
