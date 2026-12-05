// Part 1: count ids with a letter appearing exactly 2x / 3x. Part 2: find the pair differing in one position.
const fs = require("fs");
const ids = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean);
let c2 = 0, c3 = 0;
for (const s of ids) {
  const cnt = {};
  for (const ch of s) cnt[ch] = (cnt[ch] || 0) + 1;
  const v = Object.values(cnt);
  if (v.includes(2)) c2++;
  if (v.includes(3)) c3++;
}
console.log(c2 * c3);
outer: for (let i = 0; i < ids.length; i++) {
  for (let j = i + 1; j < ids.length; j++) {
    const a = ids[i], b = ids[j];
    let diff = -1, n = 0;
    for (let k = 0; k < a.length && n < 2; k++) if (a[k] !== b[k]) { n++; diff = k; }
    if (n === 1) { console.log(a.slice(0, diff) + a.slice(diff + 1)); break outer; }
  }
}
