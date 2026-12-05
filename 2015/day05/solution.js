// Day 5: count strings passing two rule sets, checked with plain scans over adjacent characters.
const lines = require("fs").readFileSync(process.argv[2] || "input.txt", "utf8").split(/\s+/).filter(Boolean);

function nice1(s) {
  const vowels = [...s].filter((c) => "aeiou".includes(c)).length;
  let double = false;
  for (let i = 0; i + 1 < s.length; i++) if (s[i] === s[i + 1]) double = true;
  const bad = ["ab", "cd", "pq", "xy"].some((p) => s.includes(p));
  return vowels >= 3 && double && !bad;
}

function nice2(s) {
  let pair = false, sandwich = false;
  for (let i = 0; i + 1 < s.length; i++) if (s.indexOf(s.slice(i, i + 2), i + 2) >= 0) pair = true;
  for (let i = 0; i + 2 < s.length; i++) if (s[i] === s[i + 2]) sandwich = true;
  return pair && sandwich;
}

console.log(lines.filter(nice1).length);
console.log(lines.filter(nice2).length);
