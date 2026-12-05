// Day 4: matches per card; part 1 = 2^(m-1) points, part 2 = each card wins copies of the next m cards.
const fs = require("fs");
const cards = fs.readFileSync(process.argv[2] || "input.txt", "utf8").split("\n").filter(Boolean).map((line) => {
  const [w, h] = line.split(":")[1].split("|").map((s) => new Set(s.split(/\s+/).filter(Boolean)));
  return [...w].filter((x) => h.has(x)).length;
});
console.log(cards.reduce((a, m) => a + (m ? 2 ** (m - 1) : 0), 0));
const cnt = cards.map(() => 1);
cards.forEach((m, i) => { for (let j = i + 1; j <= i + m && j < cards.length; j++) cnt[j] += cnt[i]; });
console.log(cnt.reduce((a, b) => a + b, 0));
